//! Opt-in TOML bundle emission. The destination must be a fresh directory.
use super::{CliError, EXIT_OK, EmitMetadata, Output, RUST_NATIVE_EXECUTION_MODE, write_file};
use crate::error::at_toml_path;
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

const USAGE: &str = "expected emit toml --schema PATH --root TYPE --out NEW_DIRECTORY";

struct Request<'a> {
    schema: &'a Path,
    root: &'a str,
    out: &'a Path,
}

impl<'a> Request<'a> {
    fn parse(args: &'a [String]) -> Result<Self, CliError> {
        let mut schema = None;
        let mut root = None;
        let mut out = None;
        for pair in args.chunks(2) {
            let [key, value] = pair else {
                return Err(CliError::usage(USAGE));
            };
            match key.as_str() {
                "--schema" | "-s" if schema.is_none() => schema = Some(Path::new(value)),
                "--root" if root.is_none() => root = Some(value.as_str()),
                "--out" if out.is_none() => out = Some(Path::new(value)),
                _ => return Err(CliError::usage(USAGE)),
            }
        }
        let (Some(schema), Some(root), Some(out)) = (schema, root, out) else {
            return Err(CliError::usage(USAGE));
        };
        Ok(Self { schema, root, out })
    }

    fn input_path(&self) -> &Path {
        if self.schema == Path::new("-") {
            Path::new("<stdin>")
        } else {
            self.schema
        }
    }

    fn source(&self, output: &mut Output) -> Result<String, CliError> {
        let path = self.input_path();
        let mut sdl = String::new();
        let result = if self.schema == Path::new("-") {
            io::stdin().lock().take(1_048_577).read_to_string(&mut sdl)
        } else {
            fs::File::open(path).and_then(|file| file.take(1_048_577).read_to_string(&mut sdl))
        }
        .map_err(|error| CliError::Io {
            label: "schema".into(),
            path: path.to_owned(),
            source: error.to_string(),
        })
        .and_then(|_| {
            if sdl.len() > 1_048_576 {
                Err(at_toml_path(path, wesley_bin::TomlError::SourceLimit))
            } else {
                Ok(sdl)
            }
        });
        output.input(path, "schema", &result)?;
        result
    }
}

pub(super) fn emit(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let req = Request::parse(args)?;
    let sdl = req.source(output)?;
    let bundle = wesley_bin::emit_toml(&sdl, req.root)
        .map_err(|error| at_toml_path(req.input_path(), error))?;
    fs::create_dir(req.out).map_err(|error| CliError::Io {
        label: "new TOML bundle directory".into(),
        path: req.out.to_owned(),
        source: error.to_string(),
    })?;
    let schema = req.out.join(format!("{}.toml.schema.json", req.root));
    let starter = req.out.join(format!("{}.template.toml", req.root));
    write_file(&schema, &bundle.schema, "TOML JSON Schema")?;
    write_file(&starter, &bundle.starter, "TOML starter")?;
    let schema_hash = bundle.registry_hash;
    output.json(&EmitMetadata {
        schema_hash_qualified: format!("sha256:{schema_hash}"),
        schema_hash,
        generator: "wesley-emit-toml",
        generator_version: env!("CARGO_PKG_VERSION"),
        execution_mode: RUST_NATIVE_EXECUTION_MODE,
    })?;
    Ok(EXIT_OK)
}
