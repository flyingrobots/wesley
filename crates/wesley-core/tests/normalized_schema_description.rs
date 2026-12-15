//! Contract tests for the schema description in normalized SDL.
//!
//! The contract is the decision recorded in flyingrobots/wesley#1110: normalized
//! SDL is a fixed point, reads back with the same meaning, and never gives two
//! meanings one spelling. Baker Street round 1 on pull request 1104 (finding
//! F-1) showed the first spelling of the schema description broke all three.

use std::collections::BTreeSet;
use wesley_core::normalize_schema_sdl;

/// Description values, as decoded text. The shapes are the ones a GraphQL block
/// string cannot hold as written: closing quotes and backslashes, indented later
/// lines, blank first and last lines, carriage returns, a triple quote.
const DESCRIPTIONS: [&str; 30] = [
    "Storefront API",
    "",
    "  two leading spaces",
    "two trailing spaces  ",
    "The API we call \"storefront\"",
    "\"",
    "path C:\\",
    "line one\nline two",
    "Storefront API\n  - products\n  - checkout",
    "first\n  every later line indented\n  second",
    "first\n\tindented with a tab",
    "\nleading blank line",
    "trailing line feed\n",
    "   ",
    "\n",
    "carriage\rreturn",
    "windows\r\nline ending",
    "holds \"\"\" inside",
    "holds \\\"\\\"\\\" inside",
    "ends with an escaped triple quote \\\"\"\"",
    "tab\tinside",
    "bell \u{7} inside",
    "accents é, a check ✓ and an emoji 🎉",
    "blank\n\nline in the middle",
    "  \n\n  ",
    "text\n ",
    " \ntext",
    "first\n\n  indented after a blank line",
    "# looks like a comment",
    "\\n is two characters here",
];

/// A schema whose description decodes to `description`. The source spells it
/// as a quoted string with JSON escapes, which GraphQL reads the same way
/// (October 2021, section 2.9.4), so the test controls the decoded value.
fn described_schema(description: &str) -> String {
    let literal = serde_json::Value::from(description).to_string();
    format!("{literal} schema {{ query: Query }}\ntype Query {{ health: String! }}\n")
}

fn normalized(sdl: &str) -> String {
    normalize_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}\n{sdl}"))
}

#[test]
fn normalized_sdl_with_any_schema_description_is_a_fixed_point() {
    // Oracle: flyingrobots/wesley#1110, "normalizing already-normalized SDL:
    // identical bytes". A text that does not parse is not a fixed point either.
    let not_fixed = DESCRIPTIONS
        .iter()
        .filter(|description| {
            let first = normalized(&described_schema(description));
            normalize_schema_sdl(&first).ok().as_deref() != Some(first.as_str())
        })
        .collect::<Vec<_>>();

    assert!(
        not_fixed.is_empty(),
        "checked {} descriptions; normalizing these twice changed or broke the text: {not_fixed:#?}",
        DESCRIPTIONS.len()
    );
}

#[test]
fn distinct_schema_descriptions_have_distinct_normal_forms() {
    // Oracle: flyingrobots/wesley#1110, "canonicalization must never erase a
    // semantic distinction". With the fixed-point test this also shows the
    // description reads back unchanged: if reading the normal form of `a` gave
    // some other value `b`, normalizing it again would give `b`'s normal form,
    // which differs from `a`'s.
    let normal_forms = DESCRIPTIONS
        .iter()
        .map(|description| normalized(&described_schema(description)))
        .collect::<BTreeSet<_>>();

    assert_eq!(
        normal_forms.len(),
        DESCRIPTIONS.len(),
        "two of the {} descriptions share a normal form",
        DESCRIPTIONS.len()
    );
}

#[test]
fn empty_schema_description_and_no_description_each_read_back_as_themselves() {
    // Oracle: GraphQL October 2021 sections 3.2 and 3.3: `""` before `schema` is a
    // description whose value is the empty string, and a schema without one has
    // no description; flyingrobots/wesley#1110 says canonicalization must never
    // erase that distinction and that normalized SDL is a fixed point. The two
    // tests above compare descriptions with each other, never with "no
    // description", so they pass when `""` is read as no description (Baker
    // Street round 6 on pull request 1104, finding F-6).
    let empty = normalized(&described_schema(""));
    let absent = normalized("schema { query: Query }\ntype Query { health: String! }\n");

    assert_ne!(
        empty, absent,
        "an empty schema description and no description share the normal form:\n{empty}"
    );
    assert_eq!(
        normalized(&empty),
        empty,
        "the normal form with an empty description is not a fixed point"
    );
    assert_eq!(
        normalized(&absent),
        absent,
        "the normal form with no description is not a fixed point"
    );
}

#[test]
fn block_and_quoted_spellings_of_one_description_share_a_normal_form() {
    // Oracle: GraphQL October 2021 section 2.9.4, block string value: common
    // indentation and blank first and last lines are not part of the value.
    let block = "\"\"\"\n  Storefront API\n    - products\n    - checkout\n  \"\"\"\n\
                 schema { query: Query }\ntype Query { health: String! }\n";
    let quoted = described_schema("Storefront API\n  - products\n  - checkout");

    assert_eq!(normalized(block), normalized(&quoted));
}

#[test]
fn description_a_block_string_holds_as_written_stays_a_block_string() {
    // Oracle: the spelling type descriptions already have in normalized SDL
    // (change detection), kept for every value that reads back unchanged.
    let rendered = normalized(&described_schema("line one\nline two"));

    assert_eq!(
        rendered,
        "\"\"\"line one\nline two\"\"\"\nschema {\n  query: Query\n}\n\n\
         type Query {\n  health: String!\n}"
    );
}

#[test]
fn description_ending_in_a_quote_is_written_as_a_quoted_string() {
    // Oracle: GraphQL October 2021 section 2.9.4: a block string cannot end
    // with a quote before its closing delimiter; a quoted string escapes it.
    let rendered = normalized(&described_schema("The API we call \"storefront\""));

    assert_eq!(
        rendered,
        "\"The API we call \\\"storefront\\\"\"\nschema {\n  query: Query\n}\n\n\
         type Query {\n  health: String!\n}"
    );
}

#[test]
fn description_with_indented_later_lines_is_written_as_a_quoted_string() {
    // Oracle: GraphQL October 2021 section 2.9.4: a block string drops the
    // indentation its later lines share, so it cannot hold this value as written.
    let rendered = normalized(&described_schema("first\n  second\n  third"));

    assert_eq!(
        rendered,
        "\"first\\n  second\\n  third\"\nschema {\n  query: Query\n}\n\n\
         type Query {\n  health: String!\n}"
    );
}
