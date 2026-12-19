use super::{
    PublishCratePort, PublishDecision, dry_run_dependency_failure, execute_publish_crate_with,
    parse_version_only_args, verify_published_crates_with, wait_for_crate_version_with,
};
use crate::Error;
use crate::crates_io_verify::{IndexedCrateStatus, VerificationError, VerifiedIndexedCrate};
use crate::release_crates::PUBLISH_CRATES;
use std::ffi::OsString;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const SAMPLE_CKSUM: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER_CKSUM: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

fn verified_sample() -> VerifiedIndexedCrate {
    VerifiedIndexedCrate {
        owners: vec!["flyingrobots".to_owned()],
        cksum: SAMPLE_CKSUM.to_owned(),
    }
}

struct RecordingPublishPort {
    verify_result: Result<IndexedCrateStatus, VerificationError>,
    actions: Vec<String>,
}

impl RecordingPublishPort {
    fn new(verify_result: Result<IndexedCrateStatus, VerificationError>) -> Self {
        Self {
            verify_result,
            actions: Vec::new(),
        }
    }
}

impl PublishCratePort for RecordingPublishPort {
    fn verify_indexed(
        &mut self,
        _crate_name: &str,
        _version: &str,
    ) -> Result<IndexedCrateStatus, VerificationError> {
        self.verify_result.clone()
    }

    fn run_dry_run(&mut self, crate_name: &str) -> Result<(), Error> {
        self.actions.push(format!("dry-run:{crate_name}"));
        Ok(())
    }

    fn publish_crate(&mut self, crate_name: &str) -> Result<(), Error> {
        self.actions.push(format!("publish:{crate_name}"));
        Ok(())
    }

    fn wait_for_index(
        &mut self,
        crate_name: &str,
        _version: &str,
    ) -> Result<VerifiedIndexedCrate, Error> {
        self.actions.push(format!("wait:{crate_name}"));
        Ok(verified_sample())
    }
}

#[test]
fn official_dry_run_reports_missing_internal_dependency_as_failure() {
    let failure = dry_run_dependency_failure("wesley-emit-rust", &["wesley-core"]);
    assert_eq!(
        failure,
        "wesley-emit-rust dry-run cannot run until crates.io indexes wesley-core"
    );
}

#[test]
fn execute_publish_crate_skips_when_owner_and_checksum_verified() {
    let mut port = RecordingPublishPort::new(Ok(IndexedCrateStatus::Verified(verified_sample())));
    let decision = execute_publish_crate_with("wesley-bin", "0.4.0-alpha.3", &mut port)
        .expect("verified indexed crate should skip cleanly");

    assert_eq!(decision, PublishDecision::SkipAlreadyIndexed);
    assert!(port.actions.is_empty(), "must not publish on verified skip");
}

#[test]
fn execute_publish_crate_publishes_and_waits_when_not_indexed() {
    let mut port = RecordingPublishPort::new(Ok(IndexedCrateStatus::NotIndexed));
    let decision = execute_publish_crate_with("wesley-bin", "0.4.0-alpha.3", &mut port)
        .expect("unindexed crate should publish and verify");

    assert_eq!(decision, PublishDecision::Publish);
    assert_eq!(
        port.actions,
        vec![
            "dry-run:wesley-bin",
            "publish:wesley-bin",
            "wait:wesley-bin"
        ]
    );
}

#[test]
fn execute_publish_crate_fails_closed_on_security_and_verification_errors() {
    let cases = vec![
        VerificationError::UnauthorizedOwners {
            crate_name: "wesley-bin".to_owned(),
            observed: vec!["squatter".to_owned()],
            expected: vec!["flyingrobots".to_owned()],
        },
        VerificationError::ChecksumMismatch {
            crate_name: "wesley-bin".to_owned(),
            version: "0.4.0-alpha.3".to_owned(),
            indexed_cksum: SAMPLE_CKSUM.to_owned(),
            local_cksum: OTHER_CKSUM.to_owned(),
        },
        VerificationError::MalformedOwners {
            crate_name: "wesley-bin".to_owned(),
            detail: "empty owners".to_owned(),
        },
        VerificationError::HttpTransport {
            url: "https://crates.io/api/v1/crates/wesley-bin/owners".to_owned(),
            detail: "connection refused".to_owned(),
        },
    ];

    for err in cases {
        let mut port = RecordingPublishPort::new(Err(err.clone()));
        let result = execute_publish_crate_with("wesley-bin", "0.4.0-alpha.3", &mut port);
        assert!(
            matches!(result, Err(Error::CheckFailed { .. })),
            "expected CheckFailed for {err:?}, got {result:?}"
        );
        assert!(
            port.actions.is_empty(),
            "must never publish or skip on verification error {err:?}"
        );
    }
}

#[test]
fn wait_for_crate_version_retries_not_indexed_and_transient_errors_until_verified() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("build tokio runtime");
    let attempts = Arc::new(AtomicUsize::new(0));
    let attempts_clone = Arc::clone(&attempts);

    let verified = runtime
        .block_on(wait_for_crate_version_with(
            "wesley-cli-canon",
            "0.4.0-alpha.3",
            5,
            Duration::from_millis(1),
            move |_, _| {
                let attempt = attempts_clone.fetch_add(1, Ordering::SeqCst) + 1;
                match attempt {
                    1 => Ok(IndexedCrateStatus::NotIndexed),
                    2 => Err(VerificationError::UnexpectedHttpStatus {
                        url: "https://index.crates.io/we/sl/wesley-cli-canon".to_owned(),
                        status: 503,
                        body_preview: "service unavailable".to_owned(),
                    }),
                    _ => Ok(IndexedCrateStatus::Verified(verified_sample())),
                }
            },
        ))
        .expect("should succeed once verified");

    assert_eq!(attempts.load(Ordering::SeqCst), 3);
    assert_eq!(verified, verified_sample());
}

#[test]
fn wait_for_crate_version_fails_immediately_on_fatal_security_errors() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("build tokio runtime");

    for fatal_err in [
        VerificationError::UnauthorizedOwners {
            crate_name: "wesley-bin".to_owned(),
            observed: vec!["attacker".to_owned()],
            expected: vec!["flyingrobots".to_owned()],
        },
        VerificationError::ChecksumMismatch {
            crate_name: "wesley-bin".to_owned(),
            version: "0.4.0-alpha.3".to_owned(),
            indexed_cksum: SAMPLE_CKSUM.to_owned(),
            local_cksum: OTHER_CKSUM.to_owned(),
        },
    ] {
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_clone = Arc::clone(&attempts);
        let err = runtime
            .block_on(wait_for_crate_version_with(
                "wesley-bin",
                "0.4.0-alpha.3",
                5,
                Duration::from_millis(1),
                move |_, _| {
                    attempts_clone.fetch_add(1, Ordering::SeqCst);
                    Err(fatal_err.clone())
                },
            ))
            .expect_err("fatal security error must fail closed");
        assert_eq!(
            attempts.load(Ordering::SeqCst),
            1,
            "fatal error must not retry"
        );
        assert!(matches!(err, Error::CheckFailed { .. }));
    }
}

#[test]
fn verify_published_crates_checks_all_crates_and_fails_closed_on_mismatch() {
    let mut visited = Vec::new();
    verify_published_crates_with("0.4.0-alpha.3", |name, _| {
        visited.push(name.to_owned());
        Ok(verified_sample())
    })
    .expect("all verified crates should pass");
    let expected: Vec<String> = PUBLISH_CRATES
        .iter()
        .map(|crate_spec| crate_spec.name.to_owned())
        .collect();
    assert_eq!(visited, expected);

    let err = verify_published_crates_with("0.4.0-alpha.3", |name, _| {
        if name == "wesley-bin" {
            Err(Error::CheckFailed {
                check: "crates.io ownership and checksum verification".to_owned(),
                failures: vec!["unauthorized owner".to_owned()],
            })
        } else {
            Ok(verified_sample())
        }
    })
    .expect_err("squatted wesley-bin must fail verification");
    assert!(matches!(err, Error::CheckFailed { .. }));
}

#[test]
fn verify_published_crates_args_accept_tag_or_version_and_reject_publish_flags() {
    let tag_args = [OsString::from("--tag"), OsString::from("v0.4.0-alpha.3")];
    assert_eq!(
        parse_version_only_args(&tag_args, "verify-published-crates").expect("parse --tag"),
        "0.4.0-alpha.3"
    );

    let ver_args = [OsString::from("--version=0.4.0-alpha.3")];
    assert_eq!(
        parse_version_only_args(&ver_args, "verify-published-crates").expect("parse --version="),
        "0.4.0-alpha.3"
    );

    let bad_args = [
        OsString::from("--tag"),
        OsString::from("v0.4.0-alpha.3"),
        OsString::from("--execute"),
    ];
    let err = parse_version_only_args(&bad_args, "verify-published-crates")
        .expect_err("publish-only flag must be rejected");
    assert!(matches!(err, Error::Usage(_)));

    let repeated_prefix = [OsString::from("--tag=--tag=v0.4.0-alpha.3")];
    let err = parse_version_only_args(&repeated_prefix, "verify-published-crates")
        .expect_err("repeated --tag= prefix must be rejected");
    assert!(matches!(err, Error::CheckFailed { .. } | Error::Usage(_)));
}

#[test]
fn wait_for_crate_version_fails_closed_after_exhausting_retries_including_429() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("build tokio runtime");
    let attempts = Arc::new(AtomicUsize::new(0));
    let attempts_clone = Arc::clone(&attempts);

    let err = runtime
        .block_on(wait_for_crate_version_with(
            "wesley-bin",
            "0.4.0-alpha.3",
            3,
            Duration::from_millis(1),
            move |_, _| {
                let attempt = attempts_clone.fetch_add(1, Ordering::SeqCst) + 1;
                match attempt {
                    1 => Ok(IndexedCrateStatus::NotIndexed),
                    2 => Err(VerificationError::UnexpectedHttpStatus {
                        url: "https://index.crates.io/we/sl/wesley-bin".to_owned(),
                        status: 429,
                        body_preview: "rate limited".to_owned(),
                    }),
                    _ => Err(VerificationError::UnexpectedHttpStatus {
                        url: "https://index.crates.io/we/sl/wesley-bin".to_owned(),
                        status: 503,
                        body_preview: "service unavailable".to_owned(),
                    }),
                }
            },
        ))
        .expect_err("exhausted retries must fail closed");

    assert_eq!(attempts.load(Ordering::SeqCst), 3);
    assert!(matches!(err, Error::CheckFailed { .. }));
}
