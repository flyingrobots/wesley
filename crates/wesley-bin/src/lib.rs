//! Native Wesley compiler profiles and external-target protocol codecs.

#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

pub mod target_protocol;
mod toml_profile;

pub use toml_profile::{
    Problem, Site, TomlBundle, TomlContract, TomlError, emit_toml, lower_toml_schema_sdl,
};
