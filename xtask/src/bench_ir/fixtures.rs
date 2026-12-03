//! Fixed synthetic SDL corpus for the IR benchmark.

pub(super) struct BenchIrFixture {
    pub(super) name: &'static str,
    pub(super) schema: String,
}

pub(super) fn bench_ir_fixtures() -> Vec<BenchIrFixture> {
    vec![
        BenchIrFixture {
            name: "wide-schema",
            schema: wide_schema_fixture(),
        },
        BenchIrFixture {
            name: "deep-input-schema",
            schema: deep_input_schema_fixture(),
        },
        BenchIrFixture {
            name: "directive-heavy-schema",
            schema: directive_heavy_schema_fixture(),
        },
        BenchIrFixture {
            name: "operation-heavy-schema",
            schema: operation_heavy_schema_fixture(),
        },
        BenchIrFixture {
            name: "extension-folding-schema",
            schema: extension_folding_schema_fixture(),
        },
    ]
}

fn wide_schema_fixture() -> String {
    let mut sdl = String::new();
    sdl.push_str("type Query {\n");
    for index in 0..75 {
        sdl.push_str(&format!("  item{index}(id: ID!): Item{index}\n"));
    }
    sdl.push_str("}\n\n");
    for index in 0..75 {
        sdl.push_str(&format!("type Item{index} {{\n"));
        sdl.push_str("  id: ID!\n");
        for field in 0..8 {
            sdl.push_str(&format!("  field{field}: String\n"));
        }
        sdl.push_str("}\n\n");
    }
    sdl
}

fn deep_input_schema_fixture() -> String {
    let mut sdl = String::from("type Query {\n  search(input: Input0): String\n}\n\n");
    for index in 0..32 {
        sdl.push_str(&format!("input Input{index} {{\n"));
        sdl.push_str("  value: String\n");
        if index < 31 {
            sdl.push_str(&format!("  next: Input{}\n", index + 1));
        }
        sdl.push_str("}\n\n");
    }
    sdl
}

fn directive_heavy_schema_fixture() -> String {
    let mut sdl = String::from(
        "directive @tag(value: String) repeatable on OBJECT | FIELD_DEFINITION | ARGUMENT_DEFINITION\n\n",
    );
    sdl.push_str("type Query @tag(value: \"root\") {\n");
    for index in 0..120 {
        sdl.push_str(&format!(
            "  field{index}(arg: String @tag(value: \"arg{index}\")): String @tag(value: \"field{index}\")\n"
        ));
    }
    sdl.push_str("}\n");
    sdl
}

fn operation_heavy_schema_fixture() -> String {
    let mut sdl = String::from("type Query {\n");
    for index in 0..160 {
        sdl.push_str(&format!(
            "  queryOp{index}(id: ID!, filter: String): String\n"
        ));
    }
    sdl.push_str("}\n\n");
    sdl.push_str("type Mutation {\n");
    for index in 0..80 {
        sdl.push_str(&format!("  mutationOp{index}(input: String!): Boolean!\n"));
    }
    sdl.push_str("}\n");
    sdl
}

fn extension_folding_schema_fixture() -> String {
    let mut sdl =
        String::from("directive @tag(value: String) repeatable on OBJECT | FIELD_DEFINITION\n\n");
    sdl.push_str("type Query {\n  thing: Thing\n}\n\n");
    sdl.push_str("type Thing @tag(value: \"base\") {\n  id: ID!\n}\n\n");
    for index in 0..90 {
        sdl.push_str(&format!(
            "extend type Thing {{\n  extField{index}: String @tag(value: \"ext{index}\")\n}}\n\n"
        ));
    }
    sdl
}
