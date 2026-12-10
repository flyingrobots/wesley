# Watson: first deposition (frozen)

Case `bs-wesley-pr1106-r3-retro`, round 3, phase: initial inquiry. Plain voice.
Subject: `git diff 4a9b8a91c79142d504bec45305dccf5e326c4072..dc4928fdcc1148c68827347b52df6a5600d79f5f` in flyingrobots/wesley (PR #1106 as merged).

All line citations are to files in the read-only checkout at head `dc4928fdcc1148c68827347b52df6a5600d79f5f` (verified with `git rev-parse HEAD`). Basis for every observation is SOURCE (reading the bytes) plus INFERENCE about what a reader would conclude. Nothing was executed.

## Prior exposure

None. I did not read the pull request page, its comments, any `baker-street/*` branch, or the sibling case directories. Issue #1115's snapshot mentions that earlier Baker Street findings F-6 and F-7 exist; I saw only that one sentence.

## Audience

1. Maintainer: the repository owner.
2. Consumer: a user of `wesley-core` or the `wesley` CLI upgrading across this change, reading `CHANGELOG.md` and `crates/wesley-core/README.md`.
3. Engineer: the person building normalized-SDL root handling (PR #1104) on `resolve_root_types` and `implicit_root_types`, reading the doc comments.
4. Future test maintainer: reading `crates/wesley-core/tests/explicit_schema_roots.rs`.

## Material read

- `front_office/change.diff` (708 lines, all of it).
- `front_office/issue-1040.json`, `issue-1115.json`, `issue-1110.json` (title, state, body).
- In the checkout: `crates/wesley-core/src/adapters/apollo/schema_roots.rs` (whole file); `crates/wesley-core/README.md` (whole file); `CHANGELOG.md` lines 1-75; `crates/wesley-core/src/adapters/apollo.rs` lines 245-285; `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs` lines 20-95; `crates/wesley-bin/src/operation.rs` lines 25-60; `docs/cli.md` lines 15-30 and 150-180; `docs/getting-started.md` lines 100-135.
- Text searches over `*.md` and `crates/*/src` for root-type wording and for callers of the root model.

Not read: `pr-meta.json` (not assigned; it may carry pull request text), the other tests in the repository, the GraphQL specification, graphql-js.

## Per-perspective answers

### Maintainer

Do I need to change anything? Nothing is forced. Can I tell from this? Mostly. The change says what it fixed, names the three entry points, and names the follow-up (#1115). Three things I could not settle from the text: what #1115 will reject (W-F-1), what graphql-js does with an implicit-root schema that an extension rebinds (W-F-2), and whether pages outside the README that describe `schema operations` were meant to stay as they are (W-F-6).

### Consumer (library and CLI)

Do I need to change anything? Yes, if my schema has a `schema { ... }` definition that leaves out a kind while a type named `Query`, `Mutation` or `Subscription` exists, or if I match on error text. The CHANGELOG entry tells me this clearly, gives the exact new message, and covers the shorthand-query case. I can follow it and know what to do as a library user.

As a CLI user I can tell that `wesley schema operations` and `wesley emit` change. I cannot tell that `wesley operation selections --schema` changes (W-F-4), nor what `wesley emit` now does with the type that stopped being a root (W-F-5), nor which input file an absent-root failure is reported against (W-F-7).

### Engineer building on `resolve_root_types` / `implicit_root_types`

Do I need to change anything? I need to adopt the `Option` slots and `root_type_name`. Can I tell from this? The slot model, the two schema forms, and the intended slot-by-slot comparison are clear. I cannot tell from the doc comments that replacing an existing root is a known gap scheduled to become an error (W-F-3), or what `declared` / `is_declared` mean once a binding has been replaced (W-F-8). The comparison described on `implicit_root_types` has no caller at this head (W-F-9).

### Future test maintainer

I can follow the test file and know what each test pins. Names state the behavior, and the three oracle comments say where the expected result comes from, including that the last test pins Wesley's own rule and not GraphQL's. One gap in what the file tells me: W-F-10.

## Observations

### W-F-1: README and CHANGELOG give different scopes for what #1115 will reject

- Severity: LOW. Status: CONFIRMED (the two texts differ). Origin: INTRODUCED.
- Cited text:
  - `crates/wesley-core/README.md#L52-L52`: "This is a known gap: flyingrobots/wesley#1115 tracks rejecting the implicit case."
  - `CHANGELOG.md#L70-L70`: "a binding for a kind that already has a root replaces it, and flyingrobots/wesley#1115 will make this an error."
  - `front_office/issue-1115.json` Acceptance: "Duplicate bindings for one operation kind (in `schema` and `extend schema` together) are rejected."
- Reader: consumer; maintainer.
- Wrong action: a consumer whose schema has `schema { query: A }` plus `extend schema { query: B }` reads the README, concludes only the implicit case is slated for rejection, and keeps relying on last-wins. The CHANGELOG and the issue say that case will be rejected too.
- Note: the CHANGELOG states the future rejection as settled ("will make this an error") while #1115 is open. It is labeled as future, so I do not count that as confusion between proposed and shipped.

### W-F-2: the README's account of graphql-js for the implicit case does not match the issue it points to

- Severity: LOW. Status: HYPOTHESIS as to which account is right; CONFIRMED that they differ. Origin: INTRODUCED.
- Cited text:
  - `crates/wesley-core/README.md#L52-L52`: "graphql-js does not accept this: it rejects a second binding of a kind, and without a `schema` definition it keeps the type of the default name."
  - `front_office/issue-1115.json` Background: graphql-js "rejects an extension that binds an operation kind the schema already has ... With no `schema` definition, the type named `Mutation` is the implicit mutation root (§3.3.1), so a second binding redefines it."
- Reader: maintainer implementing #1115; consumer moving a schema from graphql-js.
- Wrong action: the README says graphql-js keeps the default-named type (no rejection) in the implicit case, yet says #1115 will reject that case; the issue reasons that graphql-js treats it as a redefinition. The implementer cannot tell from these two texts which reference behavior is the oracle, and may write the #1115 test against the wrong one. A consumer cannot tell whether a schema that works in graphql-js will keep working.
- Next check (not done here): read graphql-js `UniqueOperationTypesRule` and `extendSchema` for a document with `type Mutation` and `extend schema { mutation: Other }` and no schema definition.

### W-F-3: the `resolve_root_types` doc comment presents replacement as specification behavior and does not mention the known gap

- Severity: MODERATE. Status: CONFIRMED (text), impact conditional on the engineer relying on it. Origin: INTRODUCED.
- Cited text: `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L127-L131`: "Without a schema definition, each kind defaults to the object type named `Query`, `Mutation` or `Subscription` when that type is defined or extended in the document, and `extend schema` bindings replace or add to those defaults (GraphQL specification, October 2021, sections 3.3.1 and 3.3.2)."
- Reader: the engineer building normalized SDL on this function (PR #1104).
- What the reader concludes: that replacing a default root through `extend schema` is behavior the cited specification sections define, and so a stable contract. The same change's README (`crates/wesley-core/README.md#L52-L52`) calls replacement "a known gap" that graphql-js does not accept, and #1115 plans to reject it. The doc comment carries neither statement and no pointer to #1115. It also says nothing about several bindings of one kind under a `schema` definition (last wins, per the README).
- Wrong action: build canonical `schema { ... }` output, and the content hashes that #1110 calls a public contract, on replaced roots as if they were valid resolved state, without knowing those documents are scheduled to become errors.
- Rationale for MODERATE and its uncertainty: the reader is a named audience and the text is the one that reader is told to rely on; the consequence is bounded to documents the project already considers invalid. If the front office judges that bound to make the consequence minor, LOW is defensible.

### W-F-4: the CHANGELOG's list of affected CLI commands leaves out `wesley operation selections`

- Severity: LOW. Status: CONFIRMED. Origin: INTRODUCED.
- Cited text:
  - `CHANGELOG.md#L70-L70`: "The output of `wesley schema operations` and `wesley emit` changes the same way for these schemas (#1040)."
  - `crates/wesley-bin/src/operation.rs#L36-L38`: `wesley operation selections` with `--schema` calls `resolve_operation_selections_with_schema_input`, one of the three functions the entry names.
- Reader: CLI user who does not know the library function names.
- Wrong action: read the last sentence as the complete list of affected commands and not expect `wesley operation selections --schema` to start failing with "Schema does not define a <kind> root operation type" for the same schemas.

### W-F-5: "changes the same way" does not say what `wesley emit` now does with the type that is no longer a root

- Severity: LOW. Status: HYPOTHESIS (I did not establish what emit does; the text does not say). Origin: INTRODUCED.
- Cited text:
  - `CHANGELOG.md#L70-L70`: "The output of `wesley schema operations` and `wesley emit` changes the same way for these schemas (#1040)."
  - `crates/wesley-emit-rust/README.md#L43-L43` and `crates/wesley-emit-typescript/README.md#L44-L44`: the emitters work by "omitting the root types named by the supplied operations".
- Reader: user of `wesley emit rust|typescript|le-binary-*` with an explicit `schema` definition and an ordinary type named `Mutation`, `Subscription` or `Query`.
- What the reader cannot tell: the operation bindings for that type disappear (clear). Whether the type now appears as an ordinary model declaration or codec in generated code, where before it was omitted as a root, is not stated. Generated code that is checked in or compiled downstream could gain a declaration.
- Wrong action: upgrade expecting only bindings to be removed, and be surprised by added generated declarations (or a name collision) in emitted output.
- Next check (not done here): emit Rust and TypeScript for the first test's schema at base and head and compare.

### W-F-6: other pages still describe the listing by the three default names

- Severity: LOW. Status: CONFIRMED (text). Origin: PRE_EXISTING wording, EXPOSED by this change (the README's equivalent wording was corrected in this change; these were not).
- Cited text:
  - `docs/getting-started.md#L110-L110`: "`schema operations` lists the fields of `Query`, `Mutation`, and `Subscription` with their arguments and result types:"
  - `docs/cli.md#L24-L24` (generated from `crates/wesley-bin/src/help.rs#L20-L20`): "schema operations         List Query/Mutation/Subscription root operations"
  - `docs/cli.md#L173-L174` (from `crates/wesley-bin/src/help.rs#L139-L140`): "Emits model declarations and root operation bindings when the schema declares Query, Mutation, or Subscription fields."
  - For contrast, the change replaced "the Query, Mutation, Subscription fields" with "the fields of the root operation types" at `crates/wesley-core/README.md#L46-L46`.
- Reader: CLI user following the getting-started guide or `--help`.
- Wrong action: expect the fields of a type named `Mutation` to be listed, or bound by `emit`, whenever such a type exists; with an explicit `schema` definition that omits the kind they are not. As help-text shorthand for the operation kinds these lines are still readable; the getting-started sentence is the one that names the types literally.

### W-F-7: an absent root is reported against the operation input, while the message and the function's doc comment point at the schema

- Severity: LOW. Status: CONFIRMED (text and test). Origin: INTRODUCED (new error path); the doc comment is unchanged.
- Cited text:
  - `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs#L48-L51`: "Returns [`SelectionInput::Schema`] for schema parsing, lowering, a missing declared root or an undefined return type encountered during traversal. Invalid operation syntax, unknown fields and fragment failures report [`SelectionInput::Operation`]."
  - `crates/wesley-core/tests/explicit_schema_roots.rs#L43-L54`: the absent-root failure is pinned as `SelectionInput::Operation` with message "Schema does not define a mutation root operation type".
  - `crates/wesley-bin/src/operation.rs#L40-L45`: the CLI attaches the error to the operation file's path when the input is `Operation`.
- Reader: consumer branching on `SelectionResolutionError::input`; CLI user reading the error.
- What the reader cannot tell: the doc comment lists "a missing declared root" under `Schema` and does not list an absent root kind under either input. The message begins "Schema does not define", and the CLI prints it against the operation file. Neither the CHANGELOG nor the README says which input this failure is attributed to.
- Wrong action: treat every "root" failure as a schema-input failure, or look for the fault in the wrong file.

### W-F-8: `declared` / `is_declared` are undocumented against the new replace semantics

- Severity: LOW. Status: CONFIRMED (text). Origin: PRE_EXISTING field; EXPOSED now that replacement is documented behavior and the struct is described as the effective roots.
- Cited text:
  - `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L55-L58`: "The effective root operation types of one schema document."
  - `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L63-L64`: "Root type names named in a `schema { ... }` definition or extension."
  - `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L78-L80`: `is_declared` has no doc comment.
  - `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L319-L319`: every bound name is inserted and none is removed when a later binding replaces it.
- Reader: the engineer building on this model.
- Wrong action: read `is_declared(name)` as "this type is currently a root bound explicitly". It is true for a name that a later binding replaced, and false for an implicit default. Using it to decide what goes in a canonical `schema` block would include superseded names or miss defaults.

### W-F-9: the comparison described on `implicit_root_types` is a proposed use with no caller at this head

- Severity: INFORMATIONAL. Status: CONFIRMED. Origin: INTRODUCED.
- Cited text: `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L172-L175`: "[`resolve_root_types`] starts from this map when the document has no schema definition. Comparing the two maps slot by slot with [`RootTypes::root_type_name`] tells whether a document's root bindings mean the same as the implicit form."
- Reader: the engineer; a maintainer.
- Observation: the only caller of `implicit_root_types` at this head is `resolve_root_types` (`schema_roots.rs#L149-L149`). The comparison is described, not performed or tested anywhere in the change. The cases I walked by reading (explicit `schema { query: Query }` with and without other default-named types; extension-only bindings) agree with the sentence. No wrong action identified; the reader should know the sentence is unexercised.

### W-F-10: the test file's header claims the root-binding contracts, and no test covers replacement

- Severity: INFORMATIONAL. Status: CONFIRMED. Origin: INTRODUCED.
- Cited text:
  - `crates/wesley-core/tests/explicit_schema_roots.rs#L1-L1`: "//! Contracts for implicit, explicit, and extension-declared schema root bindings."
  - `crates/wesley-core/README.md#L52-L52`: "among several bindings for one kind the last in document order wins".
- Reader: future test maintainer.
- Observation: the documented replace and last-wins behavior has no test in this file. Given #1115 plans to remove that behavior, leaving it unpinned may be deliberate; the file does not say so. A maintainer cannot tell from the tests whether last-wins is a contract or an accident. No wrong action identified beyond that uncertainty.

## What read cleanly

- The CHANGELOG entry's core statement, the exact error message, and the shorthand-query case.
- The README's first three sentences on roots.
- The `RootTypes` and `root_type_name` doc comments.
- Test names and the three oracle comments (`explicit_schema_roots.rs#L295-L298`, `#L334-L340`, `#L393-L397`); the last one states plainly that it pins Wesley's rule and that graphql-js would reject the input.

## Limits

- Simulated reader assessment, not a usability study. No probes were run and no repairs are prescribed.
- I did not verify any statement about graphql-js or the GraphQL specification (W-F-2, W-F-3 rest on the texts disagreeing with each other, not on which is right).
- I did not establish what `wesley emit` produces for the affected schemas (W-F-5 is a statement about what the text leaves unsaid).
- I did not read the Node package, the Wasm bridge, or the playground for descriptions of root handling, and searched only `*.md` files and `crates/*/src` for stale wording.
- Whether the test file would fail on the unfixed code, and whether the tests meet `docs/testing-standard.md`, were not assessed here.
- The phrase "it replaces an implicit default wherever that type appears" (`crates/wesley-core/README.md#L52-L52`) I could not parse with confidence; I did not raise it separately because I could not name a wrong action beyond those in W-F-1 and W-F-2.
