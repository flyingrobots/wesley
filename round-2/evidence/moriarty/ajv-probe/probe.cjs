const Ajv = require('ajv');
const fs = require('fs');
const [,, fixturePath, ...schemas] = process.argv;
for (const sp of schemas) {
  for (const useDefaults of [false, true]) {
    const schema = JSON.parse(fs.readFileSync(sp, 'utf8'));
    const ajv = new Ajv({ useDefaults, strict: false, allErrors: true });
    const validate = ajv.compile(schema);
    const data = JSON.parse(fs.readFileSync(fixturePath, 'utf8'));
    const ok = validate(data);
    console.log([sp.split('/').pop(), 'useDefaults=' + useDefaults, ok ? 'valid' : 'invalid',
      'after:' + JSON.stringify(data.capabilities), ok ? '' : JSON.stringify(validate.errors.map(e => e.instancePath + ' ' + e.message))].join('\t'));
  }
}
