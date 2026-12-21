//! Public contract tests for `wesley_bin::target_protocol` (`wesley-target-v1`).
//!
//! Oracle: `schemas/wesley-target-{request,response,diagnostic,artifact-manifest}-v1.schema.json`,
//! `docs/adr/ADR-0005-project-manifest-target-binding.md`, and the checked-in
//! `test/fixtures/external-targets/hello-wesley-target` golden fixtures.

#![allow(
    clippy::expect_used,
    reason = "integration tests assert fixture and setup preconditions with descriptive diagnostics"
)]

#[path = "target_protocol/request.rs"]
mod request;
#[path = "target_protocol/response.rs"]
mod response;
#[path = "target_protocol/schema_oracle.rs"]
mod schema_oracle;
#[path = "target_protocol/staging.rs"]
mod staging;
