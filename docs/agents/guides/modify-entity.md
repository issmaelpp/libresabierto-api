---
id: GUIDE-modify-entity
type: guide
status: derived
updated: 2026-12-18
---

# Receta: modificar una entidad existente

Aplicable a cambios de columnas, restricciones, enums o relaciones sobre tablas ya documentadas.

## Pasos

1. **Leé la ficha** `db/entities/<dominio>/<tabla>.md` completa (columnas, FKs, relaciones, notas).
2. **Revisá sus GAP activos** en `gaps/index.md` (columna "Fichas afectadas").
3. **Verificá en código** — todas las fichas tienen `verified_against_code: false`. Confirmá:
   - `database/migrations/*.rs` (estructura real),
   - `src/models/` (casts, `$fillable`/atributos, relaciones),
   - Guard/validación de la ruta si el cambio expone datos.
4. **Evaluá impacto**:
   - Nueva FK → `db/relations/fk-graph.md` y §Relaciones entrantes de la entidad padre.
   - Nueva relación de modelo → `db/relations/matrix.md` y ficha.
   - Nuevo enum/valor → `db/enums.md`.
   - Nueva restricción/índice → `db/constraints.md`.
5. **Actualizá la documentación** según `conventions.md` §Mantenimiento.
6. **Cerrá GAP** si tu cambio lo resuelve: anotá el `GAP-###` en el mensaje de commit y movelo a resuelto cuando corresponda.

## Reglas

- No agregues una FK nueva con `CASCADE` sobre una tabla con soft delete sin decidir explícitamente si querés borrado lógico en cascada (`GAP-030`).
- No reutilices nombres de índice/constraint existentes sin verificar `\d <tabla>`.
- Si agregás una columna `NOT NULL` sobre tabla con datos, definí default o estrategia por pasos (`GAP-019`).
- Mantené la nomenclatura de IDs de `conventions.md`.

## Checklist de cierre

- [ ] Ficha actualizada (columnas, FK, notas).
- [ ] `fk-graph.md`/`matrix.md` actualizados si aplica.
- [ ] `enums.md`/`constraints.md` actualizados si aplica.
- [ ] `migrations/<MIG>.md` creado si hubo migración nueva.
- [ ] `verified_against_code` pasa a `true` en las fichas que tocaste y verificaste.
