//! Applications on the schema available to consumer-owned semantic profiles.

/// One directive written on a schema definition or extension.
#[derive(Debug)]
pub struct SchemaDirectiveApplication {
    pub(crate) name: String,
    pub(crate) arguments: Vec<SchemaDirectiveArgument>,
}

impl SchemaDirectiveApplication {
    /// The directive's spelling in the SDL, without the leading at sign.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The supplied arguments in SDL order.
    pub fn arguments(&self) -> &[SchemaDirectiveArgument] {
        &self.arguments
    }
}

/// One supplied argument and its original SDL literal.
#[derive(Debug)]
pub struct SchemaDirectiveArgument {
    pub(crate) name: String,
    pub(crate) literal_sdl: String,
}

impl SchemaDirectiveArgument {
    /// The argument name as written in the SDL.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value's exact SDL, before any JSON or scalar conversion.
    pub fn literal_sdl(&self) -> &str {
        &self.literal_sdl
    }
}
