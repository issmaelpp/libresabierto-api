---
id: GUIDE-add-migration
type: guide
status: derived
updated: 2026-12-18
---

# Receta: agregar una migración

Las migraciones son archivos Rust en `database/migrations/`. Esta base documental no modifica el esquema; solo lo documenta.

## Pasos

1. **Determinar el ID**: `MIG-<timestamp del archivo sin .rs>`, p. ej. `MIG-2026_12_18_000010` para `2026_12_18_000010_create_x_tables.rs`.
2. **Crear** `db/migrations/MIG-<timestamp>.md` con:
   - frontmatter (`id`, `type: migration`, `file`, `creates`, `alters`),
   - tablas creadas/alteradas con enlace a `ENT-`,
   - restricciones y enums introducidos,
   - notas de riesgo (orden, soft delete, FK).
3. **Fila en el ledger** `db/migrations/index.md` y en `db/overview.md` §Cronología.
4. **Por cada tabla nueva**: crear ficha `db/entities/<dominio>/<tabla>.md` con las 8 secciones obligatorias y agregarla a `db/entities/index.md`.
5. **Por cada tabla alterada**: actualizar §Columnas (agregar columna Origen = nuevo `MIG`), §Claves foráneas y §Restricciones e índices.
6. **Por cada FK nueva**: agregar fila a `db/relations/fk-graph.md` y a §Relaciones entrantes del padre.
7. **Por cada relación de modelo nueva**: agregar `REL-` a `db/relations/matrix.md` y a la ficha.
8. **Por cada enum nuevo**: agregar a `db/enums.md`.
9. **Por cada restricción/índice nuevo**: agregar a `db/constraints.md`.
10. **Actualizar** `db/domains/<dominio>.md` y `domains.md` si cambian conteos.
11. **Registrar** en `gaps/` lo que quede sin verificar.

## Riesgos a revisar antes de escribir la migración

| Riesgo | Referencia |
|---|---|
| `NOT NULL` sin default en tabla con filas | `GAP-019` |
| `CASCADE`/`RESTRICT` sobre tabla con soft delete | `GAP-030` |
| Nuevo `ON DELETE` para FK a `users` | `GAP-020` |
| UNIQUE sobre columna nullable / parcial | `db/constraints.md` |
| Índice en columna FK nueva | `GAP-034`, `GAP-035` |
| Tablas de framework | `GAP-033` (no migrar manualmente) |

## Numeración

Los timestamps actuales son `0001_01_01_*` (framework) y `2026_12_15_00000x` (dominio). Mantener el patrón de prefijo temporal para conservar el orden de ejecución.
