function mapPgType(base) {
  switch (base) {
    case 'ID':
      return 'UUID';
    case 'Int':
      return 'INTEGER';
    case 'Float':
      return 'DOUBLE PRECISION';
    case 'Boolean':
      return 'BOOLEAN';
    case 'DateTime':
      return 'TIMESTAMPTZ';
    default:
      return 'TEXT';
  }
}
export function irToPostgresSql(ir) {
  const types = Array.isArray(ir.types) ? ir.types : [];
  const tables = types.filter((t) => t.kind === 'OBJECT');
  if (tables.length === 0) return '-- Add an object type to generate Postgres DDL';

  return tables
    .map((t) => {
      const cols = (t.fields || []).map((f) => {
        const parts = [`  "${f.name}" ${mapPgType(f.type?.base || 'String')}`];
        const dir = f.directives || {};
        if (dir.wes_pk) parts.push('PRIMARY KEY');
        if (f.type?.nullable === false) parts.push('NOT NULL');
        if (dir.wes_unique) parts.push('UNIQUE');
        if (dir.wes_default?.value) {
          parts.push(`DEFAULT ${dir.wes_default.value}`);
        }
        if (dir.wes_fk?.ref) {
          const [refTable, refCol] = String(dir.wes_fk.ref).split('.');
          if (refTable && refCol) {
            parts.push(`REFERENCES "${refTable}"("${refCol}")`);
          }
        }
        return parts.join(' ');
      });
      return `CREATE TABLE IF NOT EXISTS "${t.name}" (\n${cols.join(',\n')}\n);`;
    })
    .join('\n\n');
}
