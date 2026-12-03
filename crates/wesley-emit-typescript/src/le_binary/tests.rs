use super::printer::property_key;
use super::*;
use wesley_core::{list_schema_operations_sdl, lower_schema_sdl};

const SDL: &str = "
    enum Color { RED GREEN BLUE }

    input MakeWidgetInput {
        label: String!
        count: Int!
        color: Color
        tags: [String!]!
    }

    type Widget { id: ID! label: String! }

    type Query {
        widget(id: ID!): Widget!
    }

    type Mutation {
        makeWidget(input: MakeWidgetInput!): Widget!
    }
";

fn assert_no_runtime_operation_markers(ts: &str) {
    let forbidden_constant_declaration = ["export const ", "OP", "_"].concat();
    let forbidden_phrase = ["op", "id"].join(" ");

    assert!(
        !ts.contains(&forbidden_constant_declaration),
        "unexpected runtime operation constant declaration in:\n{ts}"
    );
    assert!(
        !ts.contains(&forbidden_phrase),
        "unexpected runtime operation identifier claim in:\n{ts}"
    );
}

#[test]
#[should_panic(expected = "unexpected runtime operation constant declaration")]
fn runtime_marker_assertion_rejects_any_op_prefixed_constant() {
    let runtime_marker = ["export const ", "OP", "_DELETE_WIDGET = 42;"].concat();

    assert_no_runtime_operation_markers(&runtime_marker);
}

#[test]
fn runtime_marker_assertion_allows_schema_values_containing_op_sequence() {
    let enum_value = ["ST", "OP", "_NOW"].concat();
    let sdl = format!(
        "
        enum WorkflowState {{ {enum_value} }}
        input TransitionInput {{
            state: WorkflowState!
        }}
    "
    );
    let ir = lower_schema_sdl(&sdl).expect("schema lowers");
    let ts = emit_le_binary_typescript(&ir, &[], DEFAULT_CODEC_IMPORT);

    assert!(ts.contains(&format!("'{enum_value}'")));
    assert_no_runtime_operation_markers(&ts);
}

#[test]
fn emits_typescript_codec_for_minimal_schema() {
    let ir = lower_schema_sdl(SDL).expect("schema lowers");
    let ops = list_schema_operations_sdl(SDL).expect("operations enumerable");

    let ts = emit_le_binary_typescript(&ir, &ops, DEFAULT_CODEC_IMPORT);

    assert!(ts.contains(
        "import { Writer as RuntimeWriter, Reader as RuntimeReader, CodecError as RuntimeCodecError } from '../../codec.js';"
    ));
    assert!(ts.contains("export type Result<T> ="));
    assert!(ts.contains("export interface Writer {"));
    assert!(ts.contains("export interface Reader {"));
    assert!(ts.contains("function decodeWithBoundary<T>("));
    assert!(ts.contains("if (r.remaining() > 0) {"));
    assert!(ts.contains("export type Color =\n    | 'RED'\n    | 'GREEN'\n    | 'BLUE';"));
    assert!(ts.contains("case 'RED': w.writeU32Le(0); return;"));
    assert!(ts.contains("case 'BLUE': w.writeU32Le(2); return;"));
    assert!(ts.contains("export interface MakeWidgetInput"));
    assert!(ts.contains("label: string;"));
    assert!(ts.contains("color: Color | null;"));
    assert!(ts.contains("tags: string[];"));
    assert!(ts.contains("export interface MakeWidgetVars"));
    assert!(ts.contains("input: MakeWidgetInput;"));
    assert!(ts.contains("export function encodeMakeWidgetVars(v: MakeWidgetVars): Uint8Array"));
    assert!(
        ts.contains("export function decodeMakeWidgetVars(b: Uint8Array): Result<MakeWidgetVars>")
    );
}

#[test]
fn emits_codec_for_output_object_types_but_not_operation_roots() {
    let ir = lower_schema_sdl(SDL).expect("schema lowers");
    let ops = list_schema_operations_sdl(SDL).expect("operations enumerable");

    let ts = emit_le_binary_typescript(&ir, &ops, DEFAULT_CODEC_IMPORT);

    // An output `type Widget` now gets a codec...
    assert!(ts.contains("// ─── type Widget ───"), "{ts}");
    assert!(ts.contains("export function _encWidget(w: Writer, v: Widget): void"));
    assert!(ts.contains("export function _decWidget(r: Reader): Widget"));
    // ...but the Mutation/Query operation roots do not.
    assert!(!ts.contains("_encMutation"), "{ts}");
    assert!(!ts.contains("_encQuery"), "{ts}");
}

#[test]
fn emits_le_binary_typescript_from_golden_fixture() {
    let sdl = include_str!("../../../../test/fixtures/typescript-emitter/le-binary-codec.graphql");
    let expected =
        include_str!("../../../../test/fixtures/typescript-emitter/le-binary-codec.generated.ts");
    let ir = lower_schema_sdl(sdl).expect("golden schema lowers");
    let ops = list_schema_operations_sdl(sdl).expect("golden operations enumerable");

    let actual = emit_le_binary_typescript(&ir, &ops, DEFAULT_CODEC_IMPORT);

    assert_eq!(actual, expected);
    assert_no_runtime_operation_markers(&actual);
}

#[test]
fn encodes_nullable_with_option_tag_and_required_inline() {
    let ir = lower_schema_sdl(SDL).expect("schema lowers");
    let ops = list_schema_operations_sdl(SDL).expect("operations enumerable");

    let ts = emit_le_binary_typescript(&ir, &ops, DEFAULT_CODEC_IMPORT);

    // required String field -> direct writeString call
    assert!(ts.contains("w.writeString(v.label);"));
    // required Int field -> direct writeI32Le call
    assert!(ts.contains("w.writeI32Le(v.count);"));
    // nullable enum field -> writeOption wrapping enum encoder
    assert!(ts.contains("w.writeOption(v.color, (w, x) => _encColor(w, x));"));
    // required list of String! -> writeList without option wrapper
    assert!(ts.contains("w.writeList(v.tags, (w, x) => w.writeString(x));"));
}

#[test]
fn quotes_property_keys_that_are_not_identifiers() {
    assert_eq!(property_key("ok"), "ok");
    assert_eq!(property_key("camelCase_2"), "camelCase_2");
    assert_eq!(property_key("with space"), "'with space'");
    assert_eq!(property_key(""), "''");
}

#[test]
fn bracket_accesses_non_identifier_input_object_fields_from_ast() {
    let ir = serde_json::from_value(serde_json::json!({
        "version": "1.0.0",
        "types": [{
            "name": "OddInput",
            "kind": "INPUT_OBJECT",
            "directives": {},
            "fields": [{
                "name": "with space",
                "type": {"base":"String", "nullable":false, "isList":false},
                "directives": {}
            }]
        }]
    }))
    .expect("the IR fixture describes the non-identifier field");

    let ts = emit_le_binary_typescript(&ir, &[], DEFAULT_CODEC_IMPORT);

    assert!(ts.contains("'with space': string;"));
    assert!(ts.contains("w.writeString(v['with space']);"));
    assert!(ts.contains("'with space': r.readString(),"));
    assert!(
        !ts.contains("v.'with space'"),
        "property access must be syntax-aware:\n{ts}"
    );
}

#[test]
fn does_not_emit_runtime_operation_constants() {
    let ir = lower_schema_sdl(SDL).expect("schema lowers");
    let ops = list_schema_operations_sdl(SDL).expect("operations enumerable");

    let ts = emit_le_binary_typescript(&ir, &ops, DEFAULT_CODEC_IMPORT);
    assert_no_runtime_operation_markers(&ts);
}
