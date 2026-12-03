//! The native CLI owns both output streams and the durable receipt.
mod catalog;
mod invocation;
mod record;
mod storage;

use crate::error::CliError;
use catalog::{COMMANDS, result_id};
use record::{envelope, write_json};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs::File,
    io::{self, Write},
    path::Path,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
pub(crate) struct Output {
    pub(crate) machine: bool,
    values: Vec<Value>,
    diagnostics: Vec<(String, String)>,
    inputs: Vec<Value>,
}
impl Output {
    pub(crate) fn text(&mut self, text: impl Into<String>) {
        self.values.push(Value::String(text.into()));
    }
    pub(crate) fn diagnostic(&mut self, code: &str, message: String) {
        self.diagnostics.push((code.to_owned(), message));
    }
    pub(crate) fn json(&mut self, value: &impl serde::Serialize) -> Result<(), CliError> {
        self.values.push(serde_json::to_value(value)?);
        Ok(())
    }
    pub(crate) fn input(
        &mut self,
        path: &Path,
        label: &str,
        result: &Result<String, CliError>,
    ) -> Result<(), CliError> {
        use sha2::{Digest, Sha256};
        let path = serde_json::to_value(path)?;
        self.inputs.push(match result {
            Ok(s) => {
                json!({"path":path,"role":label,"sha256":hex::encode(Sha256::digest(s.as_bytes()))})
            }
            Err(_) => json!({"path":path,"role":label,"error":"input.unavailable"}),
        });
        Ok(())
    }
}

struct Run {
    id: String,
    path: String,
    receipt: File,
    seq: u64,
    machine: bool,
    ending: bool,
}

impl Run {
    fn emit(&mut self, event: &str, id: &str, body: Value) -> io::Result<()> {
        let line = envelope(&self.id, self.seq, event, id, body);
        self.seq += 1;
        if event != "run" {
            write_json(&mut self.receipt, &line)?;
        }
        if event.starts_with("receipt.") {
            return Ok(());
        }
        if self.machine {
            if matches!(event, "error" | "warning") {
                write_json(&mut record::stderr()?, &line)
            } else {
                write_json(&mut record::stdout()?, &line)
            }
        } else {
            match event {
                "result" => match line["value"].as_str() {
                    Some(s) => writeln!(record::stdout()?, "{s}"),
                    None => writeln!(
                        record::stdout()?,
                        "{}",
                        serde_json::to_string_pretty(&line["value"])?
                    ),
                },
                "error" | "warning" => writeln!(
                    record::stderr()?,
                    "{}",
                    line["problem"].as_str().unwrap_or("command failed")
                ),
                "command" => writeln!(
                    record::stdout()?,
                    "{} — {}",
                    line["name"].as_str().unwrap_or_default(),
                    line["intent"].as_str().unwrap_or_default()
                ),
                "schema" => writeln!(
                    record::stdout()?,
                    "{} {}",
                    line["id"].as_str().unwrap_or_default(),
                    line["version"].as_str().unwrap_or_default()
                ),
                _ => Ok(()),
            }
        }
    }
    fn common(&mut self, event: &str, fields: Value) -> io::Result<()> {
        self.emit(event, &format!("parley-vous.{event}"), fields)
    }
    fn discovery(&mut self, cmd: &str, all: bool) -> io::Result<()> {
        let schemas = catalog::declarations()?;
        for &(name, intent) in COMMANDS.iter().filter(|(name, _)| all || *name == cmd) {
            let ids = schemas
                .iter()
                .filter(|(id, _)| id.starts_with("parley-vous.") || *id == result_id(name))
                .map(|(id, _)| json!({"id":id,"version":"1.0.0"}))
                .collect::<Vec<_>>();
            self.common("command",json!({"name":name,"intent":intent,"effects":catalog::effects(name,false),"secrets":[],"emits":ids}))?;
        }
        for (id, schema) in schemas {
            if all || id.starts_with("parley-vous.") || id == result_id(cmd) {
                self.common("schema", json!({"id":id,"version":"1.0.0","schema":schema}))?;
            }
        }
        Ok(())
    }
    fn perform(
        &mut self,
        args: &[String],
        raw: &[String],
        cwd: &str,
        local_error: Option<io::Error>,
    ) -> io::Result<u8> {
        let (cmd, help, all) = invocation::route(args);
        let bootstrap = self.emit(
            "run",
            "parley-vous.run.bootstrap",
            json!({"tool":"wesley","v":VERSION,"paths":{"receipt":self.path}}),
        );
        let discovery = all || help;
        let inputs = if discovery {
            Vec::new()
        } else {
            invocation::declared_inputs(&cmd, args, Path::new(cwd))
        };
        self.common(
            "receipt.head",
            json!({
                "tool":"wesley","v":VERSION,"argv":raw,
                "resolved":{"command":cmd,"cwd":cwd,"human":!self.machine},
                "inputs":inputs,
                "effects":catalog::effects(&cmd,discovery)
            }),
        )?;
        bootstrap?;
        if let Some(error) = local_error {
            self.common("warning", json!({"code":"receipt.local_unavailable","problem": format!("Using the state directory for the receipt: {error}")}))?;
        }
        let mut out = Output {
            machine: self.machine,
            ..Default::default()
        };
        let mut code = 0;
        if all || (help && self.machine) {
            self.discovery(&cmd, all || cmd == "wesley")?;
        } else {
            let status = crate::run(args, &mut out);
            if !out.inputs.is_empty() {
                self.common("receipt.inputs", json!({"inputs":out.inputs}))?;
            }
            for value in out.values {
                let id = if self.machine {
                    result_id(&cmd)
                } else {
                    "wesley.human.result".to_owned()
                };
                self.emit("result", &id, json!({"value":value}))?;
            }
            let error = match status {
                Ok(0) => None,
                Ok(c) if cmd == "schema diff" => {
                    code = c;
                    None
                }
                Ok(_) => Some((
                    "command.invalid",
                    "The command reported a failing check.".to_owned(),
                )),
                Err(e) => Some((e.code(), e.to_string())),
            };
            for (code, problem) in out.diagnostics {
                self.common("error", json!({"code":code,"problem":problem}))?;
            }
            if let Some((id, reason)) = error {
                code = 2;
                self.common("error", json!({"code":id,"problem":reason}))?;
            }
        }
        self.ending = true;
        self.common(
            "end",
            json!({"status":code,"receipt":self.path,"redacted":false}),
        )?;
        self.receipt.sync_data()?;
        Ok(code)
    }
}

fn startup(id: &str, problem: String, machine: bool) -> u8 {
    let line = envelope(
        id,
        0,
        "startup.failed",
        "parley-vous.startup.failed",
        json!({"tool":"wesley","v":VERSION,"code":"startup.unavailable","problem":problem}),
    );
    let written = record::stderr().and_then(|mut dst| {
        if machine {
            write_json(&mut dst, &line)
        } else {
            writeln!(dst, "{problem}")
        }
    });
    if written.is_ok() { 3 } else { 4 }
}

pub(crate) fn execute(values: impl Iterator<Item = OsString>) -> u8 {
    let mut raw = vec!["wesley".to_owned()];
    let mut invalid_utf8 = false;
    for value in values {
        match value.into_string() {
            Ok(s) => raw.push(s),
            Err(_) => {
                invalid_utf8 = true;
                raw.push(String::new());
            }
        }
    }
    let (human, args) = invocation::options(&raw);
    let machine = !human;
    let id = match record::identity() {
        Ok(id) => id,
        Err(error) => return startup("identity-unavailable", error.to_string(), machine),
    };
    if invalid_utf8 {
        return startup(&id, "argument is not UTF-8".into(), machine);
    }
    let cwd = match std::env::current_dir() {
        Ok(c) => c,
        Err(e) => return startup(&id, e.to_string(), machine),
    };
    let Some(cwd) = cwd.to_str() else {
        return startup(&id, "working directory is not UTF-8".into(), machine);
    };
    let (path, receipt, local_error) = match storage::reserve(&id, Path::new(cwd)) {
        Ok(r) => r,
        Err(e) => return startup(&id, format!("cannot create receipt: {e}"), machine),
    };
    let mut run = Run {
        id,
        path,
        receipt,
        seq: 0,
        machine,
        ending: false,
    };
    match run.perform(&args, &raw, cwd, local_error) {
        Ok(status) => status,
        Err(e) => {
            if !run.ending {
                let line = envelope(
                    &run.id,
                    run.seq,
                    "error",
                    "parley-vous.error",
                    json!({"code":"output.unwritable","problem":e.to_string()}),
                );
                let _ = record::stderr().and_then(|mut dst| {
                    if machine {
                        write_json(&mut dst, &line)
                    } else {
                        writeln!(dst, "{e}")
                    }
                });
                let _ = write_json(&mut run.receipt, &line);
                run.seq += 1;
                let end = envelope(
                    &run.id,
                    run.seq,
                    "end",
                    "parley-vous.end",
                    json!({"status":4,"receipt":run.path,"redacted":false}),
                );
                let _ = write_json(&mut run.receipt, &end);
                if machine {
                    let _ = record::stdout().and_then(|mut dst| write_json(&mut dst, &end));
                }
            }
            4
        }
    }
}
