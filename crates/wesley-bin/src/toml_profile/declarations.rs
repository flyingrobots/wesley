//! Check original syntax before directive arguments become JSON values.

use std::collections::BTreeMap;

use wesley_core::{
    DeclarationKind, DirectiveDefinition, DirectiveLocation, ProfileSource, SourceDeclaration,
};

use super::{Problem, Site, TomlError};

const DIRECTIVE: &str = "wes_toml";

pub(super) struct Names<'a> {
    sdl: &'a str,
    declarations: BTreeMap<&'a str, &'a SourceDeclaration>,
    overrides: BTreeMap<&'a str, &'a str>,
}

impl<'a> Names<'a> {
    pub(super) fn check(
        sdl: &'a str,
        source: &'a ProfileSource,
        root: &str,
    ) -> Result<Self, TomlError> {
        let mut names = Self {
            sdl,
            declarations: BTreeMap::new(),
            overrides: BTreeMap::new(),
        };
        for declaration in source.declarations() {
            let coordinate = declaration.coordinate.as_str();
            if coordinate == "@wes_toml"
                && !source
                    .directive_definition(DIRECTIVE)
                    .is_some_and(compatible)
            {
                return Err(names.reject_site(declaration, Problem::InvalidDefinition));
            }
            if matches!(
                declaration.kind,
                DeclarationKind::Type | DeclarationKind::Field | DeclarationKind::EnumValue
            ) {
                names.insert(declaration, root)?;
            }
            for directive in declaration
                .directives
                .iter()
                .filter(|d| d.name == DIRECTIVE)
            {
                let Some(value) = wire_override(declaration.kind, &directive.arguments) else {
                    return Err(names.reject_site(declaration, Problem::InvalidOverride));
                };
                if names.overrides.insert(coordinate, value).is_some() {
                    return Err(names.reject_site(declaration, Problem::InvalidOverride));
                }
            }
        }
        if !names
            .declarations
            .get(root)
            .is_some_and(|site| site.kind == DeclarationKind::Type)
        {
            return Err(TomlError::MissingRoot(root.to_owned()));
        }
        // Extensions are folded into the shape even without a base definition.
        // Check actual declaration sites while their coordinates are available.
        for site in source.declarations() {
            let Some(name) = site.field_type.as_deref() else {
                continue;
            };
            if !matches!(name, "Int" | "Float" | "String" | "ID" | "Boolean")
                && !names.declarations.contains_key(name)
            {
                return Err(names.reject_site(site, Problem::UnsupportedType));
            }
        }
        Ok(names)
    }

    fn insert(&mut self, site: &'a SourceDeclaration, root: &str) -> Result<(), TomlError> {
        if let Some(previous) = self.declarations.insert(&site.coordinate, site) {
            if site.coordinate == root {
                return Err(self.reject_site(site, Problem::AmbiguousRoot));
            }
            return Err(TomlError::Collision {
                wire: site.coordinate.clone(),
                first: self.position(previous),
                second: self.position(site),
            });
        }
        Ok(())
    }

    fn position(&self, declaration: &SourceDeclaration) -> Site {
        // Offsets come from this parse. Convert only on refusal, never once per field.
        let prefix = self.sdl.get(..declaration.offset).unwrap_or_default();
        let mut line = 1u32;
        let mut column = 1u32;
        let mut chars = prefix.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\r' || ch == '\n' {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                line = line.saturating_add(1);
                column = 1;
            } else {
                column = column.saturating_add(1);
            }
        }
        Site {
            coordinate: declaration.coordinate.clone(),
            line,
            column,
        }
    }

    fn reject_site(&self, site: &SourceDeclaration, problem: Problem) -> TomlError {
        TomlError::Rejected {
            site: self.position(site),
            problem,
        }
    }

    pub(super) fn reject(&self, coordinate: &str, problem: Problem) -> TomlError {
        self.declarations
            .get(coordinate)
            .map_or(TomlError::Profile, |site| self.reject_site(site, problem))
    }

    pub(super) fn wire(&self, coordinate: &str, member: &str) -> String {
        self.overrides
            .get(coordinate)
            .map_or_else(|| snake_case(member), |name| (*name).to_owned())
    }

    pub(super) fn enum_wire(&self, coordinate: &str, member: &str) -> String {
        self.overrides.get(coordinate).map_or_else(
            || snake_case(member).to_ascii_uppercase(),
            |name| (*name).to_owned(),
        )
    }

    pub(super) fn collision(&self, wire: String, first: &str, second: &str) -> TomlError {
        let (Some(a), Some(b)) = (self.declarations.get(first), self.declarations.get(second))
        else {
            return TomlError::Profile;
        };
        let (first, second) = if a.offset <= b.offset { (a, b) } else { (b, a) };
        TomlError::Collision {
            wire,
            first: self.position(first),
            second: self.position(second),
        }
    }
}

fn compatible(definition: &DirectiveDefinition) -> bool {
    use DirectiveLocation as L;
    !definition.repeatable
        && definition.locations == [L::EnumValue, L::FieldDefinition, L::InputFieldDefinition]
        && definition.arguments.len() == 2
        && ["key", "value"].iter().all(|expected| {
            definition.arguments.iter().any(|argument| {
                argument.name == *expected
                    && argument.r#type.base == "String"
                    && argument.r#type.nullable
                    && !argument.r#type.is_list
                    && argument.default_value.is_none()
            })
        })
}

fn wire_override(kind: DeclarationKind, arguments: &[(String, Option<String>)]) -> Option<&str> {
    let [(key, Some(value))] = arguments else {
        return None;
    };
    match kind {
        DeclarationKind::Field
            if key == "key"
                && !value.is_empty()
                && value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')) =>
        {
            Some(value)
        }
        DeclarationKind::EnumValue if key == "value" && !value.is_empty() => Some(value),
        _ => None,
    }
}

fn snake_case(name: &str) -> String {
    let mut output = String::new();
    let mut letters = name.bytes().peekable();
    let mut previous = b'_';
    while let Some(current) = letters.next() {
        let acronym =
            previous.is_ascii_uppercase() && letters.peek().is_some_and(u8::is_ascii_lowercase);
        if current.is_ascii_uppercase()
            && (previous.is_ascii_lowercase() || previous.is_ascii_digit() || acronym)
        {
            output.push('_');
        }
        output.push(char::from(current.to_ascii_lowercase()));
        previous = current;
    }
    output
}
