---
id: DB-relations-index
type: index
status: derived
updated: 2026-12-23
---

# Relaciones y claves foráneas

El esquema y los modelos no coinciden exactamente. Usa la vista adecuada:

| Vista | Archivo | Responde |
|---|---|---|
| Matriz de relaciones declaradas | `matrix.md` | ¿Qué relaciones declaran los 36 modelos? (100 `REL-`) |
| Grafo de FKs del esquema | `fk-graph.md` | ¿Qué tabla referencia a cuál, con qué `ON DELETE`? (70 `FK-`) |
| Pivotes | `pivots.md` | ¿Cómo se modelan los N:M y con qué atributos? (7 tablas) |
| Polimórficas | `polymorphic.md` | ¿A qué entidades apuntan `target_*` / `reference_*`? (3 tablas) |

## Regla de lectura

- Si la pregunta es de **código de modelo** ("qué devuelve `$article->tags`"), usá `matrix.md` y la ficha de entidad.
- Si la pregunta es de **base de datos** ("qué pasa al borrar un dataset"), usá `fk-graph.md` y `guides/delete-semantics.md`.
- Que una FK exista **no** implica que haya relación declarada; que una relación exista **no** implica que haya FK (caso `sessions.user_id` no es relación; caso `reports.target_id` no tiene FK).

## Hallazgos globales

- 100 relaciones declaradas vs 70 FKs: varias relaciones usan FK implícita por convención (`HasMany` sin `foreign_key`), y hay FKs sin inversa declarada.
- Inversas no declaradas: `gaps/undeclared-relations.md` (`GAP-001` … `GAP-015`).
- Referencias polimórficas sin `morph`: `GAP-016`, `GAP-017`.
- Dos patrones N:M conviven: `BelongsToMany` (`tags`) y modelo pivote con `HasMany` (`sources`, `dataset_versions`, `surveys`, `claims`).
