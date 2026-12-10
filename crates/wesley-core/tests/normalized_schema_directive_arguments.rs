//! Contract tests for the arguments of schema-level directives in normalized SDL.
//!
//! The contract is the decision recorded in flyingrobots/wesley#1110: normalized
//! SDL is a fixed point and reads back with the same meaning. Baker Street
//! round 2 on pull request 1104 (finding M-F-1) showed that a single value given
//! for a list argument was written as a string, which Wesley then refused.

use wesley_core::{lower_schema_sdl, normalize_schema_sdl};

/// Declared argument types, from a bare enum to lists of input objects.
const ARGUMENT_TYPES: [&str; 7] = [
    "Tier", "[Tier]", "[Tier!]!", "[[Tier]]", "Plan", "[Plan!]", "[[Plan]]",
];

/// Argument values. Many do not fit every type; lowering refuses those, and the
/// family test counts only the documents lowering accepts.
const ARGUMENT_VALUES: [&str; 16] = [
    "PAID",
    "[PAID]",
    "[FREE, PAID]",
    "[[PAID]]",
    "[[FREE], [PAID]]",
    "null",
    "[]",
    "[null]",
    "{ tier: PAID }",
    "[{ tier: PAID }]",
    "[[{ tier: PAID }]]",
    "{ allowed: FREE }",
    "{ allowed: [FREE, PAID] }",
    "{ fallback: { allowed: PAID, tier: FREE } }",
    "{ others: { tier: PAID } }",
    "{ others: [{ allowed: FREE }, { tier: PAID }] }",
];

/// A schema that applies `@plan(value: ...)` at the schema level. Fields and
/// enum values are declared in name order, as normalized SDL writes them, so
/// the lowered IR of the normalized text can equal the source's.
fn schema_with_argument(argument_type: &str, value: &str) -> String {
    format!(
        "enum Tier {{ FREE PAID }}\n\
         input Plan {{ allowed: [Tier!], fallback: Plan, others: [Plan!], tier: Tier }}\n\
         directive @plan(value: {argument_type}) on SCHEMA\n\
         extend schema @plan(value: {value})\n\
         type Query {{ health: String! }}\n"
    )
}

#[test]
fn single_enum_given_for_a_list_argument_of_a_schema_directive_stays_an_enum() {
    // Oracle: GraphQL October 2021 section 3.11, input coercion of lists: a
    // single value is accepted where a list is expected, and it is still an
    // enum value, written as a bare name (section 2.9.6).
    let sdl = schema_with_argument("[Tier!]", "PAID");
    let original_ir =
        lower_schema_sdl(&sdl).unwrap_or_else(|error| panic!("SDL should lower, got {error:?}"));

    let rendered = normalize_schema_sdl(&sdl)
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}"));

    assert!(
        rendered.starts_with("extend schema @plan(value: PAID)\n\n"),
        "the single value must be written as given, as an enum name:\n{rendered}"
    );
    assert_eq!(lower_schema_sdl(&rendered), Ok(original_ir));
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn single_input_object_given_for_a_list_field_keeps_its_enums() {
    // Oracle: the same coercion rule, applied inside an input object: `others`
    // is `[Plan!]` and is given one object, whose `allowed` is `[Tier!]` and is
    // given one enum.
    let sdl = schema_with_argument("Plan", "{ others: { allowed: FREE, tier: PAID } }");

    let rendered = normalize_schema_sdl(&sdl)
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}"));

    assert!(
        rendered.starts_with(
            "extend schema @plan(value: { others: { allowed: FREE, tier: PAID } })\n\n"
        ),
        "nested single values must keep their enum names:\n{rendered}"
    );
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn every_accepted_schema_directive_argument_reads_back_from_normalized_sdl() {
    // Oracle: flyingrobots/wesley#1110, "parse, normalize, parse again:
    // semantics preserved" and "normalizing already-normalized SDL: identical
    // bytes", over every pairing of the types and values above that lowering
    // accepts. Lowering is the judge of which pairings are valid GraphQL.
    let accepted = ARGUMENT_TYPES
        .iter()
        .flat_map(|argument_type| {
            ARGUMENT_VALUES
                .iter()
                .map(move |value| schema_with_argument(argument_type, value))
        })
        .filter_map(|sdl| lower_schema_sdl(&sdl).ok().map(|ir| (sdl, ir)))
        .collect::<Vec<_>>();

    let broken = accepted
        .iter()
        .filter(|(sdl, ir)| {
            let rendered = normalize_schema_sdl(sdl)
                .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}\n{sdl}"));
            lower_schema_sdl(&rendered).as_ref() != Ok(ir)
                || normalize_schema_sdl(&rendered).as_ref() != Ok(&rendered)
        })
        .map(|(sdl, _)| sdl)
        .collect::<Vec<_>>();

    assert!(
        accepted.len() >= 40,
        "only {} of {} pairings lowered; the family no longer covers the argument shapes",
        accepted.len(),
        ARGUMENT_TYPES.len() * ARGUMENT_VALUES.len()
    );
    assert!(
        broken.is_empty(),
        "checked {} accepted pairings; these do not read back from their normal form: {broken:#?}",
        accepted.len()
    );
}
