use super::*;

fn os_args(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn bench_ir_options_use_advisory_defaults() {
    assert_eq!(
        BenchIrOptions::parse(&[]).unwrap(),
        BenchIrOptions {
            iterations: 5,
            warmups: 1,
            json: false,
            output: None
        }
    );
}

#[test]
fn bench_ir_options_parse_report_flags() {
    let args = os_args(&[
        "--json",
        "--iterations=7",
        "--warmups",
        "0",
        "--output",
        "out/bench.json",
    ]);

    assert_eq!(
        BenchIrOptions::parse(&args).unwrap(),
        BenchIrOptions {
            iterations: 7,
            warmups: 0,
            json: true,
            output: Some(PathBuf::from("out/bench.json"))
        }
    );
}

#[test]
fn bench_ir_options_reject_zero_iterations() {
    let args = os_args(&["--iterations", "0"]);

    assert!(matches!(
        BenchIrOptions::parse(&args),
        Err(Error::Usage(message)) if message == "bench-ir --iterations must be greater than zero"
    ));
}

#[test]
fn bench_ir_fixture_corpus_covers_scale_shapes() {
    let fixtures = bench_ir_fixtures();
    let names = fixtures
        .iter()
        .map(|fixture| fixture.name)
        .collect::<Vec<_>>();

    assert_eq!(
        names,
        vec![
            "wide-schema",
            "deep-input-schema",
            "directive-heavy-schema",
            "operation-heavy-schema",
            "extension-folding-schema"
        ]
    );
    assert!(
        fixtures
            .iter()
            .any(|fixture| fixture.schema.contains("extend type Thing"))
    );
    assert!(
        fixtures
            .iter()
            .any(|fixture| fixture.schema.contains("directive @tag"))
    );
}

#[test]
fn ir_metric_counts_include_fields_directives_and_operations() {
    let ir = serde_json::json!({
        "types": [
            {
                "name": "Query",
                "directives": { "tag": {} },
                "fields": [
                    {
                        "name": "user",
                        "directives": { "cache": {} },
                        "arguments": [
                            { "name": "id", "directives": { "arg": {} } }
                        ]
                    },
                    { "name": "search" }
                ]
            },
            {
                "name": "User",
                "directives": { "tag": [{}, {}] },
                "fields": [
                    { "name": "id", "directives": { "id": {} } }
                ]
            }
        ]
    });

    let counts = ir_metric_counts(&ir);

    assert_eq!(counts.type_count, 2);
    assert_eq!(counts.field_count, 3);
    assert_eq!(counts.directive_count, 6);
    assert_eq!(counts.operation_count, 2);
}

#[test]
fn sample_summary_uses_true_even_sample_median() {
    let summary = sample_summary(&[12.0, 2.0, 6.0, 4.0]).expect("sample count fits");

    assert_eq!(summary.min, 2.0);
    assert_eq!(summary.median, 5.0);
    assert_eq!(summary.mean, 6.0);
    assert_eq!(summary.max, 12.0);
}
