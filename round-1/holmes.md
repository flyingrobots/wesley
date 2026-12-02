# SHA-lock HOLMES — identity and contracts

The Apollo adapter re-exports the two resolver functions, the origin enum, and the attributed error from the new selection module. The crate root continues to re-export the same public names. The legacy resolver unwraps the attributed error. The CLI chooses the supplied schema or operation path from its origin. Both resolvers now describe their error contracts.

The 10 documented command routes each have a straight-line CLI test. The historical diff test invokes Git from root, nested and absolute-path cases, parses the emitted locator, and compares the retrieved blob to the original bytes. Private fixtures use an exclusively owned temporary directory whose guard cleans up on unwinding. Their Git subprocesses discard inherited configuration and have an explicit fixture identity.

The test-only dependency has a regenerated lockfile. The original PR’s named-input change, public UTF-8 location tests, and removal of the extra lowering remain present. This inquiry traced this resolver and its callers. It did not examine other compiler operations for unrelated diagnostic behavior.
