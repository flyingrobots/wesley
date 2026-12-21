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
            | "--target"
            | "--old"
            | "--new"
            | "--out"
            | "--out-dir"
            | "--root"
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
    // The option whose value the next argument would be, if it takes one.
    let mut awaiting: Option<&str> = None;
    for arg in raw.iter().skip(1) {
        // `--profile` is the one option whose value a flag may not supply: `--profile --human`
        // leaves `--profile` without a value and reads `--human` as the flag it is. Every other
        // value-taking option keeps taking the next word, as it always has.
        if awaiting.is_some_and(|flag| canonical_option(flag) == "--profile")
            && arg.starts_with("--")
        {
            awaiting = None;
        }
        if awaiting.is_none() && matches!(arg.as_str(), "--human" | "--humanize") {
            human = true;
        } else {
            args.push(arg.clone());
            awaiting = if awaiting.is_none() && takes_value(arg) {
                Some(arg.as_str())
            } else {
                None
            };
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
            "--schema" if cmd != "build" => "schema",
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
    if matches!(cmd, "target verify" | "target run")
        && let Some(path) = first_positional_after_subcommand(args)
    {
        inputs.push(json!({"role":"target descriptor","path":cwd.join(path)}));
    }
    inputs
}

fn first_positional_after_subcommand(args: &[String]) -> Option<&str> {
    let mut skip_next = false;
    for arg in args.iter().skip(2) {
        if skip_next {
            skip_next = false;
            continue;
        }
        if takes_value(arg) {
            skip_next = true;
            continue;
        }
        if !arg.starts_with('-') {
            return Some(arg.as_str());
        }
    }
    None
}
