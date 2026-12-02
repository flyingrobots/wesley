# @wesley/holmes

The one remaining Node package in the Wesley repository. Its legacy report commands are exercised by the Node workspace tests.

It is private, it is not part of the Wesley compiler, and its `package.json`
marks it `legacy-compatibility`. New compiler work goes in the Rust crates.

```bash
pnpm --filter @wesley/holmes test
```
