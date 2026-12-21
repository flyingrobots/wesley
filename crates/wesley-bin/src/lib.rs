//! Native Wesley compiler profiles used before artifact generation.

#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

mod toml_profile;

pub use toml_profile::{Problem, Site, TomlContract, TomlError, lower_toml_schema_sdl};
