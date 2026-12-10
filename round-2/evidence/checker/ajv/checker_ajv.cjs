// Checker probe: Ajv 8.20.0 (loaded read-only from the checkout) on single and double flag omission.
const Ajv = require('~/git/wesley/node_modules/.pnpm/ajv@8.20.0/node_modules/ajv').default;
const fs = require('fs');
const [dir] = process.argv.slice(2);
const base = JSON.parse(fs.readFileSync(dir + '/omitted.json', 'utf8'));
const variants = {
  both_omitted: (c) => {},
  network_omitted: (c) => { c.requiresAmbientFilesystem = false; },
  ambient_omitted: (c) => { c.requiresNetwork = false; },
  both_false: (c) => { c.requiresNetwork = false; c.requiresAmbientFilesystem = false; },
};
console.log('ajv version', require('~/git/wesley/node_modules/.pnpm/ajv@8.20.0/node_modules/ajv/package.json').version);
for (const schemaName of ['head', 'base']) {
  for (const [vname, edit] of Object.entries(variants)) {
    for (const useDefaults of [false, true]) {
      const schema = JSON.parse(fs.readFileSync(`${dir}/${schemaName}.schema.json`, 'utf8')); // $schema kept
      const ajv = new Ajv({ useDefaults, strict: false, allErrors: true });
      const validate = ajv.compile(schema);
      const data = JSON.parse(JSON.stringify(base));
      edit(data.capabilities);
      const before = Object.keys(data.capabilities).filter(k => k.startsWith('requires'));
      const ok = validate(data);
      const after = Object.keys(data.capabilities).filter(k => k.startsWith('requires')).map(k => k + '=' + data.capabilities[k]);
      console.log([schemaName, vname, 'useDefaults=' + useDefaults, ok ? 'valid' : 'invalid', 'before:' + before.join(','), 'after:' + after.join(','), ok ? '' : JSON.stringify(validate.errors.map(e => e.instancePath + ' ' + e.message))].join('\t'));
    }
  }
}
