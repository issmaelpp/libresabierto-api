---
id: ENT-dataset_tag
type: pivot
domain: DOM-open-data
table: TBL-dataset_tag
model: none
migration: MIG-2026_12_15_000004
status: declared
sources:
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - src/models (Dataset::tags BelongsToMany Tag)
verified_against_code: false
related: [ENT-dataset, ENT-tag]
---

# ENT-dataset_tag — `dataset_tag`

**Resumen.** Tabla pivote N:M entre `datasets` y `tags`. Sin modelo propio; se resuelve con `Dataset.tags` / `Tag.datasets` (`BelongsToMany`).

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `dataset_tag` (`TBL-dataset_tag`) |
| Modelo | ninguno (`GAP-015`) |
| Dominio | `DOM-open-data` |
| Migración | `MIG-2026_12_15_000004` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `dataset_id` | foreign_id | No | — | FK → `datasets.id` CASCADE ON DELETE |
| `tag_id` | foreign_id | No | — | FK → `tags.id` CASCADE ON DELETE |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-dataset_tag.dataset_id` | `dataset_id` | `TBL-datasets.id` | CASCADE | `CON-dataset_tag-dataset_id_tag_id` (primero) | No |
| `FK-dataset_tag.tag_id` | `tag_id` | `TBL-tags.id` | CASCADE | `IDX-dataset_tag-tag_id` | No |

## Relaciones declaradas

Declaradas en los extremos: `REL-Dataset-tags` (`Dataset`) y `REL-Tag-datasets` (`Tag`), ambas `BelongsToMany` con pivote `dataset_tag`.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-dataset_tag-dataset_id_tag_id` — UNIQUE (`dataset_id`, `tag_id`)
- `IDX-dataset_tag-tag_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-015` — pivote puro sin modelo.
- `[inferred]` Tiene `id` y `timestamps` aunque `BelongsToMany` no los requiere.
- `[inferred]` Sin soft delete; el `CASCADE` de `dataset_id` no se dispara con el soft delete de `datasets`.
