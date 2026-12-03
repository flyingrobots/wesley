function mapZodType(type = {}) {
  const base = type.base || 'String';
  let expr = 'z.string()';
  if (base === 'ID') expr = 'z.string().uuid()';
  else if (base === 'Int') expr = 'z.number().int()';
  else if (base === 'Float') expr = 'z.number()';
  else if (base === 'Boolean') expr = 'z.boolean()';
  else if (base === 'DateTime') expr = 'z.string().datetime()';

  if (type.listWrappers?.length) {
    const leaf = type.leafNullable === false ? expr : `${expr}.nullable()`;
    return type.listWrappers.reduceRight(
      (item, wrapper) => `z.array(${item})${wrapper.nullable ? '.nullable()' : ''}`,
      leaf
    );
  }

  if (type.isList) {
    const item = type.listItemNullable === false ? expr : `${expr}.nullable()`;
    expr = `z.array(${item})`;
  }
  if (type.nullable !== false) expr = `${expr}.nullable()`;
  return expr;
}

export function irToZod(ir) {
  const types = Array.isArray(ir.types) ? ir.types : [];
  const objects = types.filter((t) => t.kind === 'OBJECT');
  if (objects.length === 0) return '// Add an object type to generate Zod schemas';

  const header = `import { z } from 'zod';\n\n`;
  const blocks = objects.map((t) => {
    const fields = (t.fields || []).map((f) => `  ${f.name}: ${mapZodType(f.type)},`);
    return `export const ${t.name}Schema = z.object({\n${fields.join('\n')}\n});`;
  });
  return header + blocks.join('\n\n');
}
