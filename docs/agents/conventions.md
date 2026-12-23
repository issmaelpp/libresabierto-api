---
id: DOC-conventions
type: reference
status: declared
updated: 2026-12-18
---

# Convenciones de la base documental

## Identificadores

| Prefijo | Entidad | Patrón | Ejemplo |
|---|---|---|---|
| `TBL-` | tabla | `TBL-<tabla>` | `TBL-articles` |
| `MDL-` | modelo | `MDL-<Modelo>` | `MDL-Article` |
| `ENT-` | ficha de entidad | `ENT-<tabla singular>` | `ENT-article` |
| `MIG-` | migración | `MIG-<timestamp del archivo>` | `MIG-2026_12_15_000002` |
| `REL-` | relación declarada | `REL-<Modelo>-<relación>` | `REL-Article-author` |
| `FK-` | clave foránea | `FK-<tabla>.<columna>` | `FK-articles.author_id` |
| `CON-` | restricción | `CON-<nombre>` o `CON-<tabla>-<cols>` | `CON-articles_slug_active_unique` |
| `IDX-` | índice | `IDX-<tabla>-<cols>` | `IDX-articles-status-published_at` |
| `ENM-` | enumeración | `ENM-<tabla>_<columna>` | `ENM-articles_status` |
| `DOM-` | dominio | `DOM-<dominio>` | `DOM-journalism` |
| `GAP-` | vacío o ambigüedad | `GAP-###` | `GAP-005` |

Los IDs son estables: no se renumeran. Un ID retirado se marca como obsoleto, no se reutiliza.

## Estados de verificación

| Estado | Significado |
|---|---|
| `declared` | Presente de forma textual en la documentación de origen (migración o relación de modelo). |
| `derived` | Obtenido combinando datos de la fuente (p. ej. mapeo modelo→tabla por convención, propósito de una tabla pivote). |
| `inferred` | Interpretación del autor de la documentación. Puede ser falsa. |
| `unknown` | La fuente no permite determinarlo. |

En tablas de columnas, el contenido es `declared` salvo indicación en la sección "Vacíos y notas".
Cada ficha lleva `verified_against_code: false` mientras no se haya contrastado con `database/migrations/` y `src/models/`.

## Frontmatter de ficha de entidad

```yaml
---
id: ENT-article
type: entity            # entity | pivot | framework-table
domain: DOM-journalism
table: TBL-articles
model: MDL-Article      # "none" si no hay modelo
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (definición del modelo Article)
verified_against_code: false
related: [ENT-user, ENT-category, ENT-media, ENT-tag, ENT-source]
---
```

`migration` apunta solo a la migración que **crea** la tabla. Las columnas agregadas después se listan en la ficha con su `MIG-` propio y aparecen en `db/migrations/index.md`.

## Secciones obligatorias de una ficha de entidad

1. **Identidad** — tabla, modelo, migración, soft delete, dominio.
2. **Columnas** — todas, con tipo, nulabilidad, default y restricciones. No se omiten columnas.
3. **Claves foráneas** — una línea por FK con destino, `ON DELETE`, índice y nulabilidad.
4. **Relaciones declaradas** — solo lo que declara el modelo, con `REL-`.
5. **Relaciones entrantes** — FKs de otras tablas hacia esta, con si existe inversa declarada.
6. **Restricciones e índices** — `CON-` e `IDX-`.
7. **Enumeraciones** — `ENM-` usados.
8. **Vacíos y notas** — `GAP-` y afirmaciones `[inferred]`.

## Nomenclatura

- Archivos de entidad: nombre exacto de la tabla (`survey_answers.md`).
- Archivos de migración: `<MIG-ID>.md`, sin la extensión `.rs`.
- Idioma: prosa en español; identificadores, tipos y valores en su forma técnica original (inglés).
- Valores de enum: siempre entre backticks y literales.
- Tipos: se conservan tal como los expresa la fuente (`foreign_id`, `id (PK)`, `string(36)`, `decimal(20,6)`).

## Referencias cruzadas

- Una relación se define una sola vez, en la ficha del modelo que la declara, y se referencia por `REL-`.
- El lado inverso se documenta en "Relaciones entrantes" con el `REL-` del otro extremo o con el `GAP-` que registra su ausencia.
- Las columnas agregadas por migraciones posteriores se marcan en la tabla con la columna `Origen` y enlazan a su `MIG-`.
- Nunca se duplica el detalle de otra ficha: se enlaza.

## Mantenimiento

Al agregar una migración:

1. Crear `db/migrations/<MIG-ID>.md`.
2. Agregar la fila al ledger `db/migrations/index.md`.
3. Crear o actualizar las fichas de entidad afectadas (columnas, FKs, índices).
4. Actualizar `db/relations/fk-graph.md` por cada FK nueva.
5. Actualizar `db/relations/matrix.md` por cada relación de modelo nueva.
6. Actualizar `db/enums.md` y `db/constraints.md` si corresponde.
7. Registrar en `gaps/` lo que quede sin verificar.
8. Actualizar `index.md` si aparece una entidad nueva.
