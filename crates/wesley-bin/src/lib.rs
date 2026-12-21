//! Native Wesley compiler profiles and external-target protocol codecs.

#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

pub mod target_protocol;
mod toml_profile;

pub use toml_profile::{Problem, Site, TomlContract, TomlError, lower_toml_schema_sdl};
