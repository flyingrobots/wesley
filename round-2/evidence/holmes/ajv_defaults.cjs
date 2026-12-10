// Does Ajv 8 (the repository's pinned JS dependency) insert `default` into a validated descriptor?
const Ajv = require('~/git/wesley/node_modules/.pnpm/ajv@8.20.0/node_modules/ajv').default;
const fs = require('fs');
const [schemaPath, fixturePath] = process.argv.slice(2);
const schema = JSON.parse(fs.readFileSync(schemaPath, 'utf8'));
delete schema.$schema; // draft-07 meta-schema not registered by default in Ajv 8; validation keywords are unaffected
for (const opts of [{}, { useDefaults: true }]) {
  const ajv = new Ajv({ strict: false, ...opts });
  const data = JSON.parse(fs.readFileSync(fixturePath, 'utf8'));
  const ok = ajv.validate(schema, data);
  console.log(JSON.stringify(opts), 'valid=' + ok, 'capabilities=' + JSON.stringify(data.capabilities));
}
