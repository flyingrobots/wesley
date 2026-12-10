//! Published crates in dependency order.

/// Cargo verifies these archives together before the dependent packages publish.
pub(crate) const VERIFIED_PACKAGE_ARGS: &[&str] = &[
    "package",
    "-p",
    "wesley-ir",
    "-p",
    "wesley-cli-canon",
    "-p",
    "wesley-core",
    "--allow-dirty",
];

pub(crate) struct PublishCrate {
    pub(crate) name: &'static str,
    pub(crate) path: &'static str,
    pub(crate) dependencies: &'static [&'static str],
}

pub(crate) const PUBLISH_CRATES: &[PublishCrate] = &[
    PublishCrate {
        name: "wesley-ir",
        path: "crates/wesley-ir",
        dependencies: &[],
    },
    PublishCrate {
        name: "wesley-cli-canon",
        path: "crates/wesley-cli-canon",
        dependencies: &[],
    },
    PublishCrate {
        name: "wesley-core",
        path: "crates/wesley-core",
        dependencies: &["wesley-ir"],
    },
    PublishCrate {
        name: "wesley-emit-codec",
        path: "crates/wesley-emit-codec",
        dependencies: &["wesley-core"],
    },
    PublishCrate {
        name: "wesley-emit-rust",
        path: "crates/wesley-emit-rust",
        dependencies: &["wesley-core", "wesley-emit-codec"],
    },
    PublishCrate {
        name: "wesley-emit-typescript",
        path: "crates/wesley-emit-typescript",
        dependencies: &["wesley-core", "wesley-emit-codec"],
    },
    PublishCrate {
        name: "wesley-bin",
        path: "crates/wesley-bin",
        dependencies: &["wesley-core", "wesley-emit-rust", "wesley-emit-typescript"],
    },
];

#[cfg(test)]
mod tests;
