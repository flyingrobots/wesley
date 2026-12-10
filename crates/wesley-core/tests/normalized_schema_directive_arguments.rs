//! Contract tests for the arguments of schema-level directives in normalized SDL.
//!
//! The contract is the decision recorded in flyingrobots/wesley#1110: normalized
//! SDL is a fixed point and reads back with the same meaning. Baker Street
//! round 2 on pull request 1104 (finding M-F-1) showed that a single value given
//! for a list argument was written as a string, which Wesley then refused.

use std::collections::BTreeSet;
use wesley_core::{WesleyError, lower_schema_sdl, normalize_schema_sdl};

/// Declared argument types, from a bare enum to lists of input objects, and a
/// custom scalar, which accepts every literal kind.
const ARGUMENT_TYPES: [&str; 8] = [
    "Tier", "[Tier]", "[Tier!]!", "[[Tier]]", "Plan", "[Plan!]", "[[Plan]]", "Anything",
];

/// Argument values. Many do not fit every type; lowering refuses those, and the
/// family test counts only the documents lowering accepts.
const ARGUMENT_VALUES: [&str; 22] = [
    "\"PAID\"",
    "[\"PAID\"]",
    "{ tier: \"PAID\" }",
    "99999999999999999999",
    "\"99999999999999999999\"",
    "7",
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
        "scalar Anything\n\
         enum Tier {{ FREE PAID }}\n\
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

#[test]
fn differently_written_schema_directive_arguments_have_distinct_normal_forms() {
    // Oracle: flyingrobots/wesley#1110, "canonicalization must never erase a
    // semantic distinction". Every value above is a different literal, so for
    // one declared type no two accepted values may share a normal form. A
    // custom scalar accepts all of them, including an enum name beside the
    // string of the same spelling.
    let accepted = ARGUMENT_TYPES
        .iter()
        .flat_map(|argument_type| {
            ARGUMENT_VALUES
                .iter()
                .map(move |value| schema_with_argument(argument_type, value))
        })
        .filter(|sdl| lower_schema_sdl(sdl).is_ok())
        .collect::<Vec<_>>();

    let normal_forms = accepted
        .iter()
        .map(|sdl| {
            normalize_schema_sdl(sdl)
                .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}\n{sdl}"))
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(
        normal_forms.len(),
        accepted.len(),
        "{} accepted pairings share {} normal forms",
        accepted.len(),
        normal_forms.len()
    );
}

#[test]
fn enum_name_given_to_a_custom_scalar_argument_is_not_written_as_a_string() {
    // Oracle: GraphQL October 2021 sections 2.9.4 and 2.9.6: `PAID` and
    // `"PAID"` are different literals, and a custom scalar may tell them apart.
    let rendered = normalize_schema_sdl(&schema_with_argument("Anything", "PAID"))
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}"));

    assert!(
        rendered.starts_with("extend schema @plan(value: PAID)\n\n"),
        "the enum name must stay a name:\n{rendered}"
    );
}

#[test]
fn integer_too_wide_for_64_bits_is_not_written_as_a_string() {
    // Oracle: GraphQL October 2021 section 2.9.1: an Int literal is digits, and
    // a custom scalar may accept one of any width.
    let rendered = normalize_schema_sdl(&schema_with_argument("Anything", "99999999999999999999"))
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}"));

    assert!(
        rendered.starts_with("extend schema @plan(value: 99999999999999999999)\n\n"),
        "the integer must keep its digits, unquoted:\n{rendered}"
    );
}

#[test]
fn enum_name_on_an_undeclared_schema_directive_is_not_written_as_a_string() {
    // Oracle: the same two sections. An undeclared `wes_` directive declares
    // no argument types, so only the source says which literal was written.
    let sdl = "extend schema @wes_cfg(mode: STRICT)\ntype Query { health: String! }\n";

    let rendered = normalize_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}"));

    assert_eq!(
        rendered,
        "extend schema @wes_cfg(mode: STRICT)\n\ntype Query {\n  health: String!\n}"
    );
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn repeated_argument_on_an_undeclared_schema_directive_is_refused() {
    // Oracle: GraphQL October 2021 section 5.4.2, argument uniqueness. Lowering
    // refuses the repeat on a declared directive; on an undeclared one it keeps
    // the last value, and a normal form that did the same would be the normal
    // form of a different document.
    let sdl = "extend schema @wes_cfg(mode: A, mode: B)\ntype Query { health: String! }\n";

    let result = normalize_schema_sdl(sdl);

    assert_eq!(
        result,
        Err(WesleyError::LoweringError {
            message: "schema directive '@wes_cfg' repeats argument 'mode'".to_owned(),
            area: "directive".to_owned(),
        })
    );
}

#[test]
fn repeated_field_in_an_object_argument_of_an_undeclared_schema_directive_is_refused() {
    // Oracle: GraphQL October 2021 section 5.6.3, input object field uniqueness.
    let sdl =
        "extend schema @wes_cfg(limits: { max: A, max: B })\ntype Query { health: String! }\n";

    let result = normalize_schema_sdl(sdl);

    assert_eq!(
        result,
        Err(WesleyError::LoweringError {
            message: "schema directive '@wes_cfg' argument 'limits' repeats input field 'max'"
                .to_owned(),
            area: "directive".to_owned(),
        })
    );
}

#[test]
fn schema_directives_and_their_arguments_are_written_in_name_order() {
    // Oracle: GraphQL October 2021 sections 2.6 and 2.9.8: arguments and input
    // object fields are unordered sets. Directive order by name is the rule
    // normalized SDL applies at every other site (flyingrobots/wesley#1129
    // asks the owner whether that order is identity). Baker Street round 3:
    // two faults that kept source order passed every test.
    let scrambled = "extend schema @wes_b(z: Z, a: { y: Y, x: X }) @wes_a\n\
                     type Query { health: String! }\n";
    let ordered = "extend schema @wes_a @wes_b(a: { x: X, y: Y }, z: Z)\n\
                   type Query { health: String! }\n";

    let rendered = normalize_schema_sdl(scrambled)
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}"));

    assert_eq!(
        rendered,
        "extend schema @wes_a @wes_b(a: { x: X, y: Y }, z: Z)\n\n\
         type Query {\n  health: String!\n}"
    );
    assert_eq!(normalize_schema_sdl(ordered), Ok(rendered));
}

/// The two ways a literal nests: a list, and an object with one field.
const WRAPPERS: [(&str, &str); 2] = [("[", "]"), ("{ a: ", " }")];

/// A schema whose directive argument is `PAID` inside `depth` levels of
/// nesting, lists and objects in turn, so both kinds count towards the depth.
fn schema_with_nested_literal(depth: usize) -> String {
    let literal = WRAPPERS
        .iter()
        .cycle()
        .take(depth)
        .fold("PAID".to_owned(), |inner, (open, close)| {
            format!("{open}{inner}{close}")
        });
    format!("extend schema @wes_cfg(value: {literal})\ntype Query {{ health: String! }}\n")
}

#[test]
fn schema_directive_argument_nested_to_the_limit_normalizes() {
    // Oracle: the limit this change sets, 64 levels of list or object around a
    // value (docs/rust-standard.md 10.4: every structure built from input has
    // an explicit bound).
    let sdl = schema_with_nested_literal(64);

    let rendered = normalize_schema_sdl(&sdl)
        .unwrap_or_else(|error| panic!("64 levels should normalize, got {error:?}"));

    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn schema_directive_argument_nested_past_the_limit_is_refused() {
    // Oracle: the same limit. Baker Street round 3 (H-F-1): with no bound of
    // its own, the literal writer overflowed the stack on 460 nested lists in
    // a debug build, where lowering returned normally.
    let result = normalize_schema_sdl(&schema_with_nested_literal(65));

    assert_eq!(
        result,
        Err(WesleyError::LoweringError {
            message: "schema directive '@wes_cfg' argument 'value' nests a literal more than \
                      64 levels deep"
                .to_owned(),
            area: "directive".to_owned(),
        })
    );
}
