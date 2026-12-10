//! Resolve protocol options without consuming a command option's value.
use super::catalog::COMMANDS;
use crate::canonical_option;
use serde_json::{Value, json};
use std::path::Path;

fn takes_value(flag: &str) -> bool {
    matches!(
        canonical_option(flag),
        "--schema"
            | "--operation"
            | "--config"
            | "--old"
            | "--new"
            | "--out"
            | "--metadata-out"
            | "--format"
            | "--profile"
            | "--directive"
            | "--version-directive"
            | "--changed"
            | "--changed-file"
            | "--codec-import"
            | "--against"
            | "--base"
    )
}

pub(super) fn options(raw: &[String]) -> (bool, Vec<String>) {
    let mut human = false;
    let mut args = Vec::new();
    let mut value = false;
    for arg in raw.iter().skip(1) {
        // A flag never serves as the value of the option before it: `--profile --human` leaves
        // `--profile` without a value and reads `--human` as the flag it is.
        if value && arg.starts_with("--") {
            value = false;
        }
        if !value && matches!(arg.as_str(), "--human" | "--humanize") {
            human = true;
        } else {
            let next = !value && takes_value(arg);
            args.push(arg.clone());
            value = next;
        }
    }
    (human, args)
}

pub(super) fn route(args: &[String]) -> (String, bool, bool) {
    let first = args.first().map(String::as_str).unwrap_or("");
    let all = matches!(args,[a] if a=="--schema");
    let mut name = match first {
        "" | "-h" | "--help" | "--schema" => "wesley",
        "-V" | "--version" => "version",
        other => other,
    }
    .to_owned();
    let group = matches!(
        name.as_str(),
        "config" | "target" | "schema" | "operation" | "emit"
    );
    let mut known = COMMANDS.iter().any(|(n, _)| *n == name);
    if group && let Some(sub) = args.get(1).filter(|s| !s.starts_with('-')) {
        name = format!("{name} {sub}");
        known = COMMANDS.iter().any(|(n, _)| *n == name);
    }
    let help = known
        && (args.is_empty()
            || group && args.len() == 1
            || args.iter().any(|a| a == "--help" || a == "-h"));
    (name, help, all)
}

pub(super) fn declared_inputs(cmd: &str, args: &[String], cwd: &Path) -> Vec<Value> {
    let mut inputs = Vec::new();
    for pair in args.windows(2) {
        let role = match canonical_option(&pair[0]) {
            "--schema" => "schema",
            "--old" => "old schema",
            "--new" => "new schema",
            "--config" => "project manifest",
            "--operation" => "operation",
            "--changed-file" => "changed-file list",
            _ => continue,
        };
        let path = if role == "schema" && pair[1] == "-" {
            json!("<stdin>")
        } else {
            json!(cwd.join(&pair[1]))
        };
        inputs.push(json!({"role": role, "path": path}));
    }
    if cmd == "target verify"
        && let Some(path) = args.iter().skip(2).find(|s| !s.starts_with('-'))
    {
        inputs.push(json!({"role":"target descriptor","path":cwd.join(path)}));
    }
    inputs
}
