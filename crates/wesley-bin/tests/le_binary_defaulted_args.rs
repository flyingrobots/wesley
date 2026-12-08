//! Cross-language LE-binary round-trip and wire-parity tests for defaulted
//! operation arguments.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("wesley-{prefix}-{}-{id}", std::process::id()));
        std::fs::create_dir_all(&path).expect("temp dir should be created");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn wesley() -> Command {
    Command::new(env!("CARGO_BIN_EXE_wesley"))
}

fn run_wesley_emit(
    dir: &Path,
    subcommand: &str,
    schema: &Path,
    out: &Path,
    codec_import: Option<&str>,
) {
    let mut cmd = wesley();
    cmd.current_dir(dir)
        .args(["emit", subcommand, "--schema"])
        .arg(schema)
        .arg("--out")
        .arg(out);
    if let Some(import_path) = codec_import {
        cmd.arg("--codec-import").arg(import_path);
    }
    let output = cmd.output().expect("wesley should run");
    assert!(
        output.status.success(),
        "wesley emit {subcommand} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const RUST_CODEC_RUNTIME: &str = r#"
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodecError(pub String);

impl CodecError {
    pub fn new(message: String) -> Self {
        Self(message)
    }
}

pub struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn write_u32_le(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_i32_le(&mut self, value: i32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_f32_le(&mut self, value: f32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_bool(&mut self, value: bool) {
        self.buf.push(u8::from(value));
    }

    pub fn write_string(&mut self, value: &str) {
        let len = u32::try_from(value.len()).expect("string fits in u32");
        self.write_u32_le(len);
        self.buf.extend_from_slice(value.as_bytes());
    }

    pub fn write_option<T, F>(&mut self, value: &Option<T>, write: F)
    where
        F: FnOnce(&mut Self, &T),
    {
        match value {
            None => self.buf.push(0),
            Some(inner) => {
                self.buf.push(1);
                write(self, inner);
            }
        }
    }

    pub fn write_list<T, F>(&mut self, value: &[T], mut write: F)
    where
        F: FnMut(&mut Self, &T),
    {
        let len = u32::try_from(value.len()).expect("list fits in u32");
        self.write_u32_le(len);
        for item in value {
            write(self, item);
        }
    }

    pub fn finish(self) -> Vec<u8> {
        self.buf
    }
}

pub struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], CodecError> {
        let end = self.pos.checked_add(len).ok_or_else(|| CodecError::new("overflow".into()))?;
        let slice = self.bytes.get(self.pos..end).ok_or_else(|| CodecError::new("eof".into()))?;
        self.pos = end;
        Ok(slice)
    }

    pub fn read_u32_le(&mut self) -> Result<u32, CodecError> {
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| CodecError::new("u32".into()))?;
        Ok(u32::from_le_bytes(b))
    }

    pub fn read_i32_le(&mut self) -> Result<i32, CodecError> {
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| CodecError::new("i32".into()))?;
        Ok(i32::from_le_bytes(b))
    }

    pub fn read_f32_le(&mut self) -> Result<f32, CodecError> {
        let b: [u8; 4] = self.take(4)?.try_into().map_err(|_| CodecError::new("f32".into()))?;
        Ok(f32::from_le_bytes(b))
    }

    pub fn read_bool(&mut self) -> Result<bool, CodecError> {
        match self.take(1)?[0] {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(CodecError::new(format!("invalid bool: {other}"))),
        }
    }

    pub fn read_string(&mut self) -> Result<String, CodecError> {
        let len = usize::try_from(self.read_u32_le()?).map_err(|_| CodecError::new("len".into()))?;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_string)
            .map_err(|_| CodecError::new("utf8".into()))
    }

    pub fn read_option<T, F>(&mut self, read: F) -> Result<Option<T>, CodecError>
    where
        F: FnOnce(&mut Self) -> Result<T, CodecError>,
    {
        match self.take(1)?[0] {
            0 => Ok(None),
            1 => Ok(Some(read(self)?)),
            other => Err(CodecError::new(format!("invalid option tag: {other}"))),
        }
    }

    pub fn read_list<T, F>(&mut self, mut read: F) -> Result<Vec<T>, CodecError>
    where
        F: FnMut(&mut Self) -> Result<T, CodecError>,
    {
        let len = usize::try_from(self.read_u32_le()?).map_err(|_| CodecError::new("len".into()))?;
        let mut out = Vec::with_capacity(len.min(1024));
        for _ in 0..len {
            out.push(read(self)?);
        }
        Ok(out)
    }

    pub fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }
}
"#;

const RUST_MAIN: &str = r#"
mod codec;
#[allow(dead_code, unused_imports)]
mod generated;

use generated::*;

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let omitted = QueryItemsRequest {
        required_id: "item-1".to_string(),
        limit: None,
        sort: None,
        filter: None,
    };
    let omitted_bytes = encode_query_items_request(&omitted);
    let omitted_decoded = decode_query_items_request(&omitted_bytes).expect("omitted decodes");
    assert_eq!(omitted_decoded, omitted);

    let explicit = QueryItemsRequest {
        required_id: "item-1".to_string(),
        limit: Some(25),
        sort: Some(SortOrder::Desc),
        filter: Some("archived".to_string()),
    };
    let explicit_bytes = encode_query_items_request(&explicit);
    let explicit_decoded = decode_query_items_request(&explicit_bytes).expect("explicit decodes");
    assert_eq!(explicit_decoded, explicit);

    println!("{}", to_hex(&omitted_bytes));
    println!("{}", to_hex(&explicit_bytes));
}
"#;

const TS_CODEC_RUNTIME: &str = r#"
export class CodecError extends Error {
    constructor(message: string) {
        super(message);
    }
}

export class Writer {
    private chunks: number[] = [];

    writeU32Le(value: number): void {
        const buf = new ArrayBuffer(4);
        new DataView(buf).setUint32(0, value >>> 0, true);
        this.chunks.push(...new Uint8Array(buf));
    }

    writeI32Le(value: number): void {
        const buf = new ArrayBuffer(4);
        new DataView(buf).setInt32(0, value | 0, true);
        this.chunks.push(...new Uint8Array(buf));
    }

    writeF32Le(value: number): void {
        const buf = new ArrayBuffer(4);
        new DataView(buf).setFloat32(0, value, true);
        this.chunks.push(...new Uint8Array(buf));
    }

    writeBool(value: boolean): void {
        this.chunks.push(value ? 1 : 0);
    }

    writeString(value: string): void {
        const bytes = new TextEncoder().encode(value);
        this.writeU32Le(bytes.length);
        this.chunks.push(...bytes);
    }

    writeOption<T>(value: T | null, write: (writer: Writer, value: T) => void): void {
        if (value === null) {
            this.chunks.push(0);
        } else {
            this.chunks.push(1);
            write(this, value);
        }
    }

    writeList<T>(value: T[], write: (writer: Writer, value: T) => void): void {
        this.writeU32Le(value.length);
        for (const item of value) {
            write(this, item);
        }
    }

    finish(): Uint8Array {
        return new Uint8Array(this.chunks);
    }
}

export class Reader {
    private pos = 0;
    private view: DataView;
    private bytes: Uint8Array;

    constructor(bytes: Uint8Array) {
        this.bytes = bytes;
        this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    }

    private take(len: number): Uint8Array {
        if (this.pos + len > this.bytes.length) {
            throw new CodecError('eof');
        }
        const slice = this.bytes.subarray(this.pos, this.pos + len);
        this.pos += len;
        return slice;
    }

    readU32Le(): number {
        const start = this.pos;
        this.take(4);
        return this.view.getUint32(start, true);
    }

    readI32Le(): number {
        const start = this.pos;
        this.take(4);
        return this.view.getInt32(start, true);
    }

    readF32Le(): number {
        const start = this.pos;
        this.take(4);
        return this.view.getFloat32(start, true);
    }

    readBool(): boolean {
        const b = this.take(1)[0];
        if (b === 0) return false;
        if (b === 1) return true;
        throw new CodecError(`invalid bool: ${b}`);
    }

    readString(): string {
        const len = this.readU32Le();
        return new TextDecoder().decode(this.take(len));
    }

    readOption<T>(read: (reader: Reader) => T): T | null {
        const tag = this.take(1)[0];
        if (tag === 0) return null;
        if (tag === 1) return read(this);
        throw new CodecError(`invalid option tag: ${tag}`);
    }

    readList<T>(read: (reader: Reader) => T): T[] {
        const len = this.readU32Le();
        const out: T[] = [];
        for (let i = 0; i < len; i++) {
            out.push(read(this));
        }
        return out;
    }

    remaining(): number {
        return this.bytes.length - this.pos;
    }
}
"#;

const TS_MAIN: &str = r#"
import assert from 'node:assert/strict';
import { encodeItemsVars, decodeItemsVars } from './codec.generated.ts';

function toHex(bytes: Uint8Array): string {
    return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

const omitted = {
    requiredId: 'item-1',
    limit: null,
    sort: null,
    filter: null,
};
const omittedBytes = encodeItemsVars(omitted);
const omittedDecoded = decodeItemsVars(omittedBytes);
assert.equal(omittedDecoded.ok, true);
if (omittedDecoded.ok) {
    assert.deepEqual(omittedDecoded.value, omitted);
}

const explicit = {
    requiredId: 'item-1',
    limit: 25,
    sort: 'DESC' as const,
    filter: 'archived',
};
const explicitBytes = encodeItemsVars(explicit);
const explicitDecoded = decodeItemsVars(explicitBytes);
assert.equal(explicitDecoded.ok, true);
if (explicitDecoded.ok) {
    assert.deepEqual(explicitDecoded.value, explicit);
}

console.log(toHex(omittedBytes));
console.log(toHex(explicitBytes));
"#;

#[test]
fn defaulted_operation_arguments_round_trip_and_match_bytes_across_rust_and_typescript() {
    let dir = TempDir::new("le-binary-defaulted");
    let schema = dir.path().join("schema.graphql");
    std::fs::write(
        &schema,
        r#"
        enum SortOrder {
          ASC
          DESC
        }

        type Query {
          items(
            requiredId: ID!
            limit: Int! = 10
            sort: SortOrder! = ASC
            filter: String = "active"
          ): [String!]!
        }
        "#,
    )
    .expect("schema should write");

    let rust_crate = dir.path().join("rust_harness");
    let rust_src = rust_crate.join("src");
    std::fs::create_dir_all(&rust_src).expect("rust src dir should exist");

    std::fs::write(
        rust_crate.join("Cargo.toml"),
        r#"[package]
name = "le-binary-harness"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
"#,
    )
    .expect("Cargo.toml should write");

    let models_rs = rust_src.join("models.rs");
    let le_codec_rs = rust_src.join("le_codec.rs");
    run_wesley_emit(dir.path(), "rust", &schema, &models_rs, None);
    run_wesley_emit(
        dir.path(),
        "le-binary-rust",
        &schema,
        &le_codec_rs,
        Some("crate::codec"),
    );

    let combined_generated = format!(
        "{}\n{}\n",
        std::fs::read_to_string(&models_rs).expect("models.rs should read"),
        std::fs::read_to_string(&le_codec_rs)
            .expect("le_codec.rs should read")
            .replace(
                "use crate::codec::{CodecError, Reader, Writer};",
                "use crate::codec::{CodecError, Reader, Writer};"
            ),
    );
    std::fs::write(rust_src.join("generated.rs"), combined_generated)
        .expect("generated.rs should write");
    std::fs::write(rust_src.join("codec.rs"), RUST_CODEC_RUNTIME).expect("codec.rs should write");
    std::fs::write(rust_src.join("main.rs"), RUST_MAIN).expect("main.rs should write");

    let rust_run = Command::new("cargo")
        .current_dir(&rust_crate)
        .args(["run", "--offline", "--quiet"])
        .output()
        .expect("cargo run should execute");
    assert!(
        rust_run.status.success(),
        "Rust harness failed to compile or run:\n{}",
        String::from_utf8_lossy(&rust_run.stderr)
    );
    let rust_stdout = String::from_utf8(rust_run.stdout).expect("rust stdout utf8");
    let rust_lines: Vec<&str> = rust_stdout.lines().collect();
    assert_eq!(
        rust_lines.len(),
        2,
        "expected 2 hex lines from Rust: {rust_stdout}"
    );

    let ts_dir = dir.path().join("ts_harness");
    std::fs::create_dir_all(&ts_dir).expect("ts dir should exist");
    run_wesley_emit(
        dir.path(),
        "le-binary-typescript",
        &schema,
        &ts_dir.join("codec.generated.ts"),
        Some("./codec.ts"),
    );
    std::fs::write(ts_dir.join("codec.ts"), TS_CODEC_RUNTIME).expect("codec.ts should write");
    std::fs::write(ts_dir.join("main.mts"), TS_MAIN).expect("main.mts should write");

    let ts_run = Command::new("node")
        .current_dir(&ts_dir)
        .arg("main.mts")
        .output()
        .expect("node should execute");
    assert!(
        ts_run.status.success(),
        "TypeScript harness failed to run:\n{}",
        String::from_utf8_lossy(&ts_run.stderr)
    );
    let ts_stdout = String::from_utf8(ts_run.stdout).expect("ts stdout utf8");
    let ts_lines: Vec<&str> = ts_stdout.lines().collect();
    assert_eq!(
        ts_lines.len(),
        2,
        "expected 2 hex lines from TS: {ts_stdout}"
    );

    // Wire bytes for omitted defaulted arguments match across Rust and TypeScript.
    assert_eq!(
        rust_lines[0], ts_lines[0],
        "omitted defaulted args wire bytes must match between Rust and TypeScript"
    );
    // Required `requiredId: "item-1"` has no presence tag (06000000 + "item-1"),
    // followed by 3 omitted option tags (`00` `00` `00`).
    assert_eq!(rust_lines[0], "060000006974656d2d31000000");

    // Wire bytes for explicitly supplied defaulted arguments match across Rust and TypeScript.
    assert_eq!(
        rust_lines[1], ts_lines[1],
        "explicit defaulted args wire bytes must match between Rust and TypeScript"
    );
    // `requiredId: "item-1"` (no tag) + limit Some(25) (01 + 19000000) + sort Some(Desc=1) (01 + 01000000) + filter Some("archived") (01 + 08000000 + "archived")
    assert_eq!(
        rust_lines[1],
        "060000006974656d2d310119000000010100000001080000006172636869766564"
    );
}
