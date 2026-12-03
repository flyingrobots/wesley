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

function sqlIdentifier(name) {
  return `"${name.replaceAll('"', '""')}"`;
}

export function irToPostgresSql(ir) {
  const types = Array.isArray(ir.types) ? ir.types : [];
  const tables = types.filter((type) => type.kind === 'OBJECT');
  if (tables.length === 0) return '-- Add an object type to generate Postgres DDL';

  // PostgreSQL must see every referenced table before it resolves constraints.
  const foreignKeys = [];
  const declarations = tables.map((table) => {
    const tableName = sqlIdentifier(table.name);
    const columns = (table.fields || []).map((field) => {
      const column = sqlIdentifier(field.name);
      const type = field.type ?? {};
      const rank = type.listWrappers?.length || (type.isList ? 1 : 0);
      const columnType = mapPgType(type.base || 'String') + '[]'.repeat(rank);
      const parts = [`  ${column} ${columnType}`];
      const directives = field.directives || {};
      if (directives.wes_pk) parts.push('PRIMARY KEY');
      if (type.nullable === false) parts.push('NOT NULL');
      if (directives.wes_unique) parts.push('UNIQUE');
      if (directives.wes_default?.value) parts.push(`DEFAULT ${directives.wes_default.value}`);
      if (directives.wes_fk?.ref) {
        const [refTable, refColumn] = String(directives.wes_fk.ref).split('.');
        if (refTable && refColumn) {
          foreignKeys.push(
            `ALTER TABLE ${tableName} ADD FOREIGN KEY (${column}) REFERENCES ${sqlIdentifier(refTable)}(${sqlIdentifier(refColumn)});`
          );
        }
      }
      return parts.join(' ');
    });
    return `CREATE TABLE IF NOT EXISTS ${tableName} (\n${columns.join(',\n')}\n);`;
  });
  return [...declarations, ...foreignKeys].join('\n\n');
}
