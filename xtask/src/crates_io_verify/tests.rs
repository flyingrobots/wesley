use super::{
    AUTHORIZED_CRATES_IO_OWNERS, CargoCratePackager, CrateTarget, CratesIoEndpoints,
    CratesIoHttpPort, CurlCratesIoClient, HttpResponse, IndexedCrateStatus, LocalCratePackager,
    VerificationError, sparse_index_path, verify_indexed_crate_with,
};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use tempfile::TempDir;

const VALID_CKSUM: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER_CKSUM: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

struct StubHttp {
    responses: HashMap<String, Result<HttpResponse, VerificationError>>,
}

impl StubHttp {
    fn from_routes(routes: Vec<(String, Result<HttpResponse, VerificationError>)>) -> Self {
        Self {
            responses: routes.into_iter().collect(),
        }
    }
}

impl CratesIoHttpPort for StubHttp {
    fn get(&self, url: &str) -> Result<HttpResponse, VerificationError> {
        self.responses.get(url).cloned().unwrap_or_else(|| {
            Err(VerificationError::HttpTransport {
                url: url.to_owned(),
                detail: "unexpected URL in stub".to_owned(),
            })
        })
    }
}

struct StubPackager {
    result: Result<String, VerificationError>,
}

impl LocalCratePackager for StubPackager {
    fn package_crate_sha256(
        &self,
        _crate_name: &str,
        _version: &str,
    ) -> Result<String, VerificationError> {
        self.result.clone()
    }
}

fn test_endpoints() -> CratesIoEndpoints {
    CratesIoEndpoints {
        api_base: "https://api.example/v1".to_owned(),
        sparse_index_base: "https://index.example".to_owned(),
    }
}

fn index_line(name: &str, vers: &str, cksum: &str, yanked: bool) -> String {
    format!(
        r#"{{"name":"{name}","vers":"{vers}","deps":[],"cksum":"{cksum}","features":{{}},"yanked":{yanked}}}"#
    )
}

fn owners_json(owners: &[(&str, &str)]) -> String {
    let entries: Vec<String> = owners
        .iter()
        .map(|(kind, login)| format!(r#"{{"kind":"{kind}","login":"{login}"}}"#))
        .collect();
    format!(r#"{{"users":[{}]}}"#, entries.join(","))
}

fn create_fixture_crate(crate_name: &str, version: &str) -> TempDir {
    let dir = TempDir::new().expect("create fixture temp dir");
    let src_dir = dir.path().join("src");
    fs::create_dir_all(&src_dir).expect("create fixture src dir");
    fs::write(
        dir.path().join("Cargo.toml"),
        format!(
            "[package]\nname = \"{crate_name}\"\nversion = \"{version}\"\nedition = \"2021\"\ndescription = \"fixture\"\nlicense = \"MIT\"\n"
        ),
    )
    .expect("write fixture Cargo.toml");
    fs::write(
        dir.path().join("Cargo.lock"),
        format!("version = 4\n\n[[package]]\nname = \"{crate_name}\"\nversion = \"{version}\"\n"),
    )
    .expect("write fixture Cargo.lock");
    fs::write(src_dir.join("lib.rs"), "pub fn fixture() -> u8 { 1 }\n")
        .expect("write fixture lib.rs");
    dir
}

fn spawn_test_http_server(
    routes: HashMap<String, (u16, Vec<u8>)>,
    expected_requests: usize,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback server");
    let addr = listener.local_addr().expect("local addr");
    let routes = Arc::new(routes);
    let handle = thread::spawn(move || {
        for _ in 0..expected_requests {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut req_buf = [0_u8; 4096];
            let read = stream.read(&mut req_buf).expect("read request");
            let req = String::from_utf8_lossy(req_buf.get(..read).unwrap_or_default());
            let path = req
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let (status, body) = routes
                .get(path)
                .cloned()
                .unwrap_or_else(|| (404, b"not found".to_vec()));
            let reason = match status {
                200 => "OK",
                404 => "Not Found",
                500 => "Internal Server Error",
                _ => "Status",
            };
            let header = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream
                .write_all(header.as_bytes())
                .expect("write response header");
            stream.write_all(&body).expect("write response body");
        }
    });
    (format!("http://{addr}"), handle)
}

#[test]
fn sparse_index_path_follows_cargo_rfc_2789_layout() {
    assert_eq!(sparse_index_path("a").expect("len 1"), "1/a");
    assert_eq!(sparse_index_path("ab").expect("len 2"), "2/ab");
    assert_eq!(sparse_index_path("abc").expect("len 3"), "3/a/abc");
    assert_eq!(
        sparse_index_path("Wesley-IR").expect("len >= 4"),
        "we/sl/wesley-ir"
    );
    assert!(matches!(
        sparse_index_path("../evil"),
        Err(VerificationError::InvalidCrateName { .. })
    ));
}

#[test]
fn matching_owner_and_archive_checksum_allows_skip() {
    let endpoints = test_endpoints();
    let http = StubHttp::from_routes(vec![
        (
            "https://index.example/we/sl/wesley-bin".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: index_line("wesley-bin", "0.4.0-alpha.3", VALID_CKSUM, false),
            }),
        ),
        (
            "https://api.example/v1/crates/wesley-bin/owners".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: owners_json(&[("user", "flyingrobots")]),
            }),
        ),
    ]);
    let packager = StubPackager {
        result: Ok(VALID_CKSUM.to_owned()),
    };

    let status = verify_indexed_crate_with(
        &http,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-bin",
            version: "0.4.0-alpha.3",
        },
    )
    .expect("matching owner and checksum should verify");

    match status {
        IndexedCrateStatus::Verified(verified) => {
            assert_eq!(verified.owners, vec!["flyingrobots"]);
            assert_eq!(verified.cksum, VALID_CKSUM);
        }
        IndexedCrateStatus::NotIndexed => panic!("expected verified indexed crate"),
    }
}

#[test]
fn unauthorized_owner_fails_closed() {
    let endpoints = test_endpoints();
    let http = StubHttp::from_routes(vec![
        (
            "https://index.example/we/sl/wesley-bin".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: index_line("wesley-bin", "0.4.0-alpha.3", VALID_CKSUM, false),
            }),
        ),
        (
            "https://api.example/v1/crates/wesley-bin/owners".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: owners_json(&[("user", "squatter-account")]),
            }),
        ),
    ]);
    let packager = StubPackager {
        result: Ok(VALID_CKSUM.to_owned()),
    };

    let err = verify_indexed_crate_with(
        &http,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-bin",
            version: "0.4.0-alpha.3",
        },
    )
    .expect_err("unauthorized owner must fail closed");
    assert!(
        matches!(err, VerificationError::UnauthorizedOwners { .. }),
        "expected UnauthorizedOwners, got {err:?}"
    );
    assert!(!err.is_retryable());
}

#[test]
fn checksum_mismatch_fails_closed() {
    let endpoints = test_endpoints();
    let http = StubHttp::from_routes(vec![
        (
            "https://index.example/we/sl/wesley-bin".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: index_line("wesley-bin", "0.4.0-alpha.3", VALID_CKSUM, false),
            }),
        ),
        (
            "https://api.example/v1/crates/wesley-bin/owners".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: owners_json(&[("user", "flyingrobots")]),
            }),
        ),
    ]);
    let packager = StubPackager {
        result: Ok(OTHER_CKSUM.to_owned()),
    };

    let err = verify_indexed_crate_with(
        &http,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-bin",
            version: "0.4.0-alpha.3",
        },
    )
    .expect_err("checksum mismatch must fail closed");
    assert!(
        matches!(err, VerificationError::ChecksumMismatch { .. }),
        "expected ChecksumMismatch, got {err:?}"
    );
    assert!(!err.is_retryable());
}

#[test]
fn yanked_indexed_version_fails_closed() {
    let endpoints = test_endpoints();
    let http = StubHttp::from_routes(vec![
        (
            "https://index.example/we/sl/wesley-bin".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: index_line("wesley-bin", "0.4.0-alpha.3", VALID_CKSUM, true),
            }),
        ),
        (
            "https://api.example/v1/crates/wesley-bin/owners".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: owners_json(&[("user", "flyingrobots")]),
            }),
        ),
    ]);
    let packager = StubPackager {
        result: Ok(VALID_CKSUM.to_owned()),
    };

    let err = verify_indexed_crate_with(
        &http,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-bin",
            version: "0.4.0-alpha.3",
        },
    )
    .expect_err("yanked version must fail closed");
    assert!(
        matches!(err, VerificationError::YankedVersion { .. }),
        "expected YankedVersion, got {err:?}"
    );
}

#[test]
fn malformed_owners_or_missing_archive_fails_closed() {
    let endpoints = test_endpoints();
    let bad_owners_http = StubHttp::from_routes(vec![
        (
            "https://index.example/we/sl/wesley-cli-canon".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: index_line("wesley-cli-canon", "0.4.0-alpha.3", VALID_CKSUM, false),
            }),
        ),
        (
            "https://api.example/v1/crates/wesley-cli-canon/owners".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: r#"{"users":[]}"#.to_owned(),
            }),
        ),
    ]);
    let ok_packager = StubPackager {
        result: Ok(VALID_CKSUM.to_owned()),
    };
    let err = verify_indexed_crate_with(
        &bad_owners_http,
        &ok_packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-cli-canon",
            version: "0.4.0-alpha.3",
        },
    )
    .expect_err("empty owners list must fail closed");
    assert!(matches!(err, VerificationError::MalformedOwners { .. }));

    let good_owners_http = StubHttp::from_routes(vec![
        (
            "https://index.example/we/sl/wesley-cli-canon".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: index_line("wesley-cli-canon", "0.4.0-alpha.3", VALID_CKSUM, false),
            }),
        ),
        (
            "https://api.example/v1/crates/wesley-cli-canon/owners".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: owners_json(&[("user", "flyingrobots")]),
            }),
        ),
    ]);
    let missing_archive_packager = StubPackager {
        result: Err(VerificationError::LocalArchive {
            crate_name: "wesley-cli-canon".to_owned(),
            version: "0.4.0-alpha.3".to_owned(),
            detail: "archive missing".to_owned(),
        }),
    };
    let err = verify_indexed_crate_with(
        &good_owners_http,
        &missing_archive_packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-cli-canon",
            version: "0.4.0-alpha.3",
        },
    )
    .expect_err("missing local archive must fail closed");
    assert!(matches!(err, VerificationError::LocalArchive { .. }));
}

#[test]
fn malformed_index_empty_200_or_unreachable_registry_fails_closed() {
    let endpoints = test_endpoints();
    let packager = StubPackager {
        result: Ok(VALID_CKSUM.to_owned()),
    };

    for bad_body in ["{not-json", "   \n\t "] {
        let bad_index = StubHttp::from_routes(vec![(
            "https://index.example/we/sl/wesley-ir".to_owned(),
            Ok(HttpResponse {
                status: 200,
                body: bad_body.to_owned(),
            }),
        )]);
        let err = verify_indexed_crate_with(
            &bad_index,
            &packager,
            &endpoints,
            AUTHORIZED_CRATES_IO_OWNERS,
            CrateTarget {
                name: "wesley-ir",
                version: "0.4.0-alpha.3",
            },
        )
        .expect_err("malformed or empty 200 sparse index must fail closed");
        assert!(matches!(err, VerificationError::MalformedIndex { .. }));
    }

    let server_err = StubHttp::from_routes(vec![(
        "https://index.example/we/sl/wesley-ir".to_owned(),
        Ok(HttpResponse {
            status: 503,
            body: "service unavailable".to_owned(),
        }),
    )]);
    let err = verify_indexed_crate_with(
        &server_err,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-ir",
            version: "0.4.0-alpha.3",
        },
    )
    .expect_err("503 from sparse index must fail closed");
    assert!(err.is_retryable());
}

#[test]
fn curl_adapter_and_offline_fixture_packager_verify_and_reject_over_loopback_http() {
    let version = "0.4.0-alpha.3";
    let fixture = create_fixture_crate("wesley-fixture", version);
    let packager = CargoCratePackager::in_dir_offline(fixture.path().to_path_buf());
    let real_cksum = packager
        .package_crate_sha256("wesley-fixture", version)
        .expect("package offline fixture crate");

    let mut routes = HashMap::new();
    routes.insert(
        "/index/we/sl/wesley-fixture".to_owned(),
        (
            200,
            index_line("wesley-fixture", version, &real_cksum, false).into_bytes(),
        ),
    );
    routes.insert(
        "/api/crates/wesley-fixture/owners".to_owned(),
        (200, owners_json(&[("user", "flyingrobots")]).into_bytes()),
    );
    routes.insert(
        "/index/we/sl/wesley-bin".to_owned(),
        (
            200,
            index_line("wesley-bin", version, &real_cksum, false).into_bytes(),
        ),
    );
    routes.insert(
        "/api/crates/wesley-bin/owners".to_owned(),
        (200, owners_json(&[("user", "attacker")]).into_bytes()),
    );
    routes.insert(
        "/index/we/sl/wesley-bad-utf8".to_owned(),
        (200, vec![0xff, 0xfe, 0xfd]),
    );

    let (base, server) = spawn_test_http_server(routes, 5);
    let endpoints = CratesIoEndpoints {
        api_base: format!("{base}/api"),
        sparse_index_base: format!("{base}/index"),
    };
    let client = CurlCratesIoClient::for_local_http_test();

    let verified = verify_indexed_crate_with(
        &client,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-fixture",
            version,
        },
    )
    .expect("offline fixture crate should verify over loopback HTTP");
    assert!(matches!(verified, IndexedCrateStatus::Verified(_)));

    let err = verify_indexed_crate_with(
        &client,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-bin",
            version,
        },
    )
    .expect_err("squatted wesley-bin must fail closed over HTTP");
    assert!(matches!(err, VerificationError::UnauthorizedOwners { .. }));

    let utf8_err = verify_indexed_crate_with(
        &client,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: "wesley-bad-utf8",
            version,
        },
    )
    .expect_err("non-UTF-8 response must fail closed");
    assert!(matches!(
        utf8_err,
        VerificationError::InvalidResponse { .. }
    ));
    assert!(
        !utf8_err.is_retryable(),
        "non-UTF-8 response must not be retried"
    );

    server.join().expect("join loopback server");
}
