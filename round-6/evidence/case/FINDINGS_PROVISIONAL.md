<!-- case-input-sha256: 779d0154c16d1e30a6e4daeea2315bef485c791468e87be2314646184fe7eb53 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "mechanism": "CHANGELOG.md line 79: the sentence 'They also fail, with a lowering error in the `directive` area, ...' follows a sentence whose subject is 'The other commands (`schema lower`, `schema hash`, `schema operations`, `emit`)', so it states that those commands refuse repeated directive argument names, repeated object field names and nesting past 64 levels. They do not: the same paragraph later says lowering keeps the last value and has no 64-level bound, and Holmes and Moriarty observed the normalizer, not lowering, refusing. Impact: a consumer reading the release notes for these commands (audience 3) would rely on `schema lower`/`schema hash`/`emit` to refuse repeats they accept; the paragraph contradicts itself. Violates acceptance criterion 5 (documentation claims match the code).",
    "notes": "Origin INTRODUCED (commit 9990ec6c rewrote the paragraph). Undisclosed. Front office read the line. Watson agrees in recall (W-R-3). Repair: replace 'They also fail,' with '`normalize_schema_sdl` and `wesley normalize-sdl` also fail,'. Inside the decided scope (wording).",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-1",
      "repo:CHANGELOG.md#L79@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The description's #1110 table (Table 2) names no test for the #1104/#1106 joint regression coverage; the coverage exists in crates/wesley-core/tests/generated_contracts.rs (rooted schema family) and Holmes found acceptance criterion 4 met.",
    "notes": "No audience takes a wrong action: the coverage exists. PR_BODY follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-2",
      "evidence/holmes/HOLMES.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Watson: the owner's acceptance of the wider digest scope (schema-level directives, descriptions, @wes_package composition files) is not shown in the exhibit, yet CHANGELOG.md line 72 credits it to the #1110 decision.",
    "notes": "Withdrawn (erratum E-1) on the basis of coordinator ruling (ii): the digest change for schemas with schema-level directives or descriptions follows from the #1110 contract row 'no silent information loss'. The CHANGELOG disclosure of which digests change was checked by Holmes and Watson and is accurate. Watson agrees in recall.",
    "severity": "UNKNOWN",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-3",
      "exhibits/issue-1110.md",
      "exhibits/prior-findings.md#coordinator-rulings"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "No test covers the documented acceptance of a brace-less `schema @d` when `extend schema` binds a root (schema_roots.rs lines 163-169); Holmes's fault 1 broke it and every wesley-core test passed; his probe caught it. Code correct at head.",
    "notes": "Test gap; behavior correct. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-1",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L163-L169@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "No test pins that a control character in the schema description forces the quoted form (normalized_schema_definition.rs lines 140-145); Holmes's fault 2 survived and wrote a raw U+0007, which GraphQL forbids in source text but apollo-parser reads back. Code correct at head.",
    "notes": "Test gap; behavior correct. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-2",
      "repo:crates/wesley-core/src/domain/normalized_schema_definition.rs#L140-L145@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "mechanism": "No distinctness test compares a schema with an empty description against the same schema with none. Holmes's fault 3 (empty-schema-description-dropped: treat \"\" as no description) survived the three maintained targets run (normalized_schema_description 6/6, generated_contracts 9/9, normalized_schema_roots); his probe p03 failed. Yet the tests claim to show read-back for every listed description, and \"\" is in their own list: normalized_schema_description.rs lines 81-85 ('this also shows the description reads back unchanged'), generated_contracts.rs lines 368-370, and the description's Table 2 row (exhibits/pr-body.md line 46). Those claims are REFUTED for \"\". Impact: (a) acceptance criterion 5 (test and documentation claims match the code) and criterion 2 as the pull request presents its evidence; (b) the owner, deciding on criterion 2, would take the description read-back row as tested for every listed value. Severity LOW: the code keeps the distinction at head (Moriarty).",
    "notes": "Disposition changed from the draft's FOLLOW_UP by erratum E-2, on the decision check (Watson proposed the same). Repair W-R-2 (TEST, THIS_CHANGE): add a test that an empty schema description and no description have distinct normal forms and each is a fixed point; show it red against evidence/holmes/faults/empty-schema-description-dropped.patch in a fault tree. Inside the decided scope (schema-level description, no silent loss).",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-3",
      "evidence/holmes/faults/fault-3-result.md",
      "evidence/moriarty/MORIARTY.md",
      "evidence/checker/DECISION_CHECK.md#f-6",
      "repo:crates/wesley-core/tests/normalized_schema_description.rs#L79-L97@9990ec6c9652274682640b3d2498df6e3b1ba11a",
      "repo:crates/wesley-core/tests/generated_contracts.rs#L368-L370@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "docs/architecture.md line 71 says implicit defaults are the types the document 'declares'; the code also counts types that appear only through `extend type`.",
    "notes": "No identified adverse consequence. DOC follow-up.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-4",
      "repo:docs/architecture.md#L71@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "No test of this pull request's normalizer uses a root type that exists only through `extend type`; Moriarty's fault removing the extension clause (schema_roots.rs line 247) passed every suite the PR added and was caught only by the #1106 root-resolution test and his probe.",
    "notes": "Test gap in the PR's suites; the repository suite as a whole caught the fault. TEST follow-up. One related fault BLOCKED (cargo registry files vanished mid-run).",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-1",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L247@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-9",
    "mechanism": "The hand-written root tests do not cover `extend schema` bindings in a document with no `schema` definition; only the generated 343-document family catches that fault.",
    "notes": "Accepted: the maintained generated family test detects the fault.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "No committed test puts a Boolean or a string needing escapes into a schema-level directive argument (the 22-value table, normalized_schema_directive_arguments.rs lines 19-42). Two blind-pass faults in schema_directive_spelling.rs lines 121-144 (strings unescaped; every Boolean written as true) passed every wesley-core and wesley-bin test. Probes D and J show the code correct at head.",
    "notes": "Disputed disposition, as F-6: Watson's recall proposes REQUIRED_REPAIR (W-R-1); front office drafts FOLLOW_UP. Left for the decision check.",
    "severity": "LOW",
    "sources": [
      "evidence/blind/BLIND_PASS.md#H-F-1",
      "repo:crates/wesley-core/tests/normalized_schema_directive_arguments.rs#L19-L42@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "test/fixtures/operation-artifacts/rename_symbol.graphql, an operation-only document, normalizes to empty text that then fails to normalize; the description's 'operation documents' parenthetical among the 11 refused files is loose, though the count holds.",
    "notes": "For a document with no type-system definitions the #1110 fixed-point row does not hold (empty text does not normalize again). Origin PRE_EXISTING by inference only (base not built). The input is not a schema and no semantic distinction is erased, so it does not prevent this scoped decision. To be filed as an issue under AGENTS.md (erratum E-3).",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/blind/BLIND_PASS.md#H-F-2"
    ],
    "status": "CONFIRMED"
  }
]
```
