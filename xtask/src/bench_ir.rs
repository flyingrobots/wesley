#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]
//! Run the advisory IR benchmark and report its fixture measurements.
mod fixtures;
#[cfg(test)]
mod tests;

use crate::{
    Error, built_cli, cli_result::run_wesley_schema_lower, display_path, git_output, print_help,
};
use fixtures::bench_ir_fixtures;
use serde_json::Value;
use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub(super) fn run(args: &[OsString]) -> Result<(), Error> {
    let options = BenchIrOptions::parse(args)?;

    let root = env::current_dir()
        .map_err(|source| Error::Usage(format!("failed to resolve current directory: {source}")))?;
    let stdout = if options.json {
        built_cli::Stdout::Silent
    } else {
        built_cli::Stdout::Announce
    };
    let wesley_bin = built_cli::build_wesley(stdout)?;
    let fixture_reports = measure_fixtures(&wesley_bin, &options)?;
    let report = serde_json::json!({
        "apiVersion": "wesley.ir-benchmark/v1",
        "advisory": true,
        "gitHead": git_output(&["rev-parse", "HEAD"]).unwrap_or_else(|_| "unknown".to_string()),
        "command": "cargo xtask bench-ir",
        "lowerer": display_path(&root, &wesley_bin),
        "warmups": options.warmups,
        "iterations": options.iterations,
        "memory": {
            "peakRss": "not-captured"
        },
        "fixtures": fixture_reports
    });

    publish_report(&report, &options)
}

fn measure_fixtures(wesley_bin: &Path, options: &BenchIrOptions) -> Result<Vec<Value>, Error> {
    let directory = create_benchmark_directory(&env::temp_dir())?;
    bench_ir_fixtures()
        .into_iter()
        .map(|fixture| measure_fixture(&fixture, directory.path(), wesley_bin, options))
        .collect()
}

fn measure_fixture(
    fixture: &fixtures::BenchIrFixture,
    bench_root: &Path,
    wesley_bin: &Path,
    options: &BenchIrOptions,
) -> Result<Value, Error> {
    let schema_path = bench_root.join(format!("{}.graphql", fixture.name));
    fs::write(&schema_path, &fixture.schema).map_err(|source| {
        Error::Usage(format!(
            "failed to write benchmark fixture `{}`: {source}",
            schema_path.display()
        ))
    })?;

    for _ in 0..options.warmups {
        run_wesley_schema_lower(wesley_bin, &schema_path)?;
    }

    let mut output_bytes = 0usize;
    let mut counts = IrMetricCounts::default();
    let mut samples_ms = Vec::new();
    for _ in 0..options.iterations {
        let start = Instant::now();
        let output = run_wesley_schema_lower(wesley_bin, &schema_path)?;
        let elapsed = start.elapsed();
        output_bytes = output.len();
        let ir: serde_json::Value = serde_json::from_slice(&output).map_err(|source| {
            Error::Usage(format!(
                "benchmark output for `{}` is not valid JSON: {source}",
                fixture.name
            ))
        })?;
        counts = ir_metric_counts(&ir);
        samples_ms.push(duration_ms(elapsed));
    }

    let summary = sample_summary(&samples_ms)?;
    Ok(serde_json::json!({
        "name": fixture.name,
        "schemaBytes": fixture.schema.len(),
        "outputBytes": output_bytes,
        "typeCount": counts.type_count,
        "fieldCount": counts.field_count,
        "directiveCount": counts.directive_count,
        "operationCount": counts.operation_count,
        "samplesMs": samples_ms,
        "minMs": summary.min,
        "medianMs": summary.median,
        "meanMs": summary.mean,
        "maxMs": summary.max
    }))
}

fn publish_report(report: &Value, options: &BenchIrOptions) -> Result<(), Error> {
    let encode_report = || {
        serde_json::to_string_pretty(report).map_err(|source| {
            Error::Usage(format!("failed to serialize benchmark report: {source}"))
        })
    };

    if let Some(output_path) = &options.output {
        if let Some(parent) = output_path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).map_err(|source| {
                Error::Usage(format!(
                    "failed to create benchmark output dir `{}`: {source}",
                    parent.display()
                ))
            })?;
        }
        fs::write(output_path, encode_report()?).map_err(|source| {
            Error::Usage(format!(
                "failed to write benchmark report `{}`: {source}",
                output_path.display()
            ))
        })?;
    }

    if options.json {
        println!("{}", encode_report()?);
    } else {
        print_bench_ir_summary(report);
        if let Some(output_path) = &options.output {
            println!("report: {}", output_path.display());
        }
    }

    Ok(())
}

fn create_benchmark_directory(parent: &std::path::Path) -> Result<tempfile::TempDir, Error> {
    tempfile::Builder::new()
        .prefix("wesley-bench-ir-")
        .tempdir_in(parent)
        .map_err(|source| {
            Error::Usage(format!(
                "failed to create benchmark dir in `{}`: {source}",
                parent.display()
            ))
        })
}

fn print_bench_ir_summary(report: &serde_json::Value) {
    println!("Wesley IR benchmark advisory report");
    println!(
        "apiVersion: {}",
        report
            .get("apiVersion")
            .and_then(Value::as_str)
            .unwrap_or("")
    );
    println!("memory.peakRss: not-captured");
    println!();
    println!(
        "{:<28} {:>7} {:>7} {:>7} {:>7} {:>9} {:>9}",
        "fixture", "types", "fields", "dirs", "ops", "median", "output"
    );
    for fixture in report
        .get("fixtures")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let count = |key: &str| fixture.get(key).and_then(Value::as_u64).unwrap_or(0);
        println!(
            "{:<28} {:>7} {:>7} {:>7} {:>7} {:>8.3}ms {:>9}",
            fixture.get("name").and_then(Value::as_str).unwrap_or(""),
            count("typeCount"),
            count("fieldCount"),
            count("directiveCount"),
            count("operationCount"),
            fixture
                .get("medianMs")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            count("outputBytes")
        );
    }
}

fn duration_ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn sample_summary(samples: &[f64]) -> Result<SampleSummary, Error> {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let count = num_traits::ToPrimitive::to_f64(&sorted.len())
        .ok_or_else(|| Error::Usage("benchmark sample count cannot fit in f64".to_owned()))?;
    let sum: f64 = sorted.iter().sum();
    let (lower, upper) = sorted.split_at(sorted.len().div_euclid(2));
    let median = match (lower.last(), upper.first()) {
        (Some(left), Some(right)) if lower.len() == upper.len() => (left + right) / 2.0,
        (_, Some(middle)) => *middle,
        _ => 0.0,
    };
    Ok(SampleSummary {
        min: sorted.first().copied().unwrap_or(0.0),
        median,
        mean: if sorted.is_empty() { 0.0 } else { sum / count },
        max: sorted.last().copied().unwrap_or(0.0),
    })
}

fn ir_metric_counts(ir: &serde_json::Value) -> IrMetricCounts {
    let mut counts = IrMetricCounts::default();
    let Some(types) = ir.get("types").and_then(serde_json::Value::as_array) else {
        return counts;
    };

    counts.type_count = types.len();
    for type_def in types {
        counts.directive_count += directive_count(type_def);
        let fields = type_def
            .get("fields")
            .and_then(serde_json::Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        counts.field_count += fields.len();

        let type_name = type_def
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        if matches!(type_name, "Query" | "Mutation" | "Subscription") {
            counts.operation_count += fields.len();
        }

        for field in fields {
            counts.directive_count += directive_count(field);
            for argument in field
                .get("arguments")
                .and_then(serde_json::Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                counts.directive_count += directive_count(argument);
            }
        }
    }

    counts
}

fn directive_count(value: &serde_json::Value) -> usize {
    value
        .get("directives")
        .and_then(serde_json::Value::as_object)
        .map(|directives| {
            directives
                .values()
                .map(|directive| directive.as_array().map(Vec::len).unwrap_or(1))
                .sum()
        })
        .unwrap_or(0)
}

#[derive(Debug, PartialEq, Eq)]
struct BenchIrOptions {
    iterations: usize,
    warmups: usize,
    json: bool,
    output: Option<PathBuf>,
}

impl BenchIrOptions {
    fn parse(args: &[OsString]) -> Result<Self, Error> {
        let mut options = Self {
            iterations: 5,
            warmups: 1,
            json: false,
            output: None,
        };

        let mut index = 0;
        while let Some(argument) = args.get(index) {
            let Some(arg) = argument.to_str() else {
                return Err(Error::Usage("bench-ir options must be UTF-8".to_string()));
            };

            match arg {
                "--json" => options.json = true,
                "--iterations" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .and_then(|arg| arg.to_str())
                        .ok_or_else(|| {
                            Error::Usage("bench-ir --iterations requires a UTF-8 value".to_string())
                        })?;
                    options.iterations = parse_positive_usize("bench-ir --iterations", value)?;
                }
                value if value.starts_with("--iterations=") => {
                    let value = value.trim_start_matches("--iterations=");
                    options.iterations = parse_positive_usize("bench-ir --iterations", value)?;
                }
                "--warmups" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .and_then(|arg| arg.to_str())
                        .ok_or_else(|| {
                            Error::Usage("bench-ir --warmups requires a UTF-8 value".to_string())
                        })?;
                    options.warmups = parse_usize("bench-ir --warmups", value)?;
                }
                value if value.starts_with("--warmups=") => {
                    let value = value.trim_start_matches("--warmups=");
                    options.warmups = parse_usize("bench-ir --warmups", value)?;
                }
                "--output" => {
                    index += 1;
                    let value = args.get(index).ok_or_else(|| {
                        Error::Usage("bench-ir --output requires a path value".to_string())
                    })?;
                    options.output = Some(PathBuf::from(value));
                }
                value if value.starts_with("--output=") => {
                    options.output = Some(PathBuf::from(value.trim_start_matches("--output=")));
                }
                "--help" | "-h" => {
                    print_help();
                    return Err(Error::Usage(
                        "bench-ir help requested; see usage above".to_string(),
                    ));
                }
                other => {
                    return Err(Error::Usage(format!("unknown bench-ir option `{other}`")));
                }
            }

            index += 1;
        }

        Ok(options)
    }
}

#[derive(Default)]
struct IrMetricCounts {
    type_count: usize,
    field_count: usize,
    directive_count: usize,
    operation_count: usize,
}

struct SampleSummary {
    min: f64,
    median: f64,
    mean: f64,
    max: f64,
}

fn parse_positive_usize(label: &str, value: &str) -> Result<usize, Error> {
    let parsed = parse_usize(label, value)?;
    if parsed == 0 {
        Err(Error::Usage(format!("{label} must be greater than zero")))
    } else {
        Ok(parsed)
    }
}

fn parse_usize(label: &str, value: &str) -> Result<usize, Error> {
    const MAX_RUNS_PER_PHASE: usize = 1000;
    let count = value
        .parse::<usize>()
        .map_err(|source| Error::Usage(format!("{label} must be an integer: {source}")))?;
    if count > MAX_RUNS_PER_PHASE {
        return Err(Error::Usage(format!(
            "{label} must be at most {MAX_RUNS_PER_PHASE}"
        )));
    }
    Ok(count)
}
