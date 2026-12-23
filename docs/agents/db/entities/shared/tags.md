---
id: ENT-tag
type: entity
domain: DOM-shared
table: TBL-tags
model: MDL-Tag
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo Tag)
verified_against_code: false
related: [ENT-article, ENT-dataset, ENT-article_tag, ENT-dataset_tag]
---

# ENT-tag — `tags`

**Resumen.** Etiqueta libre reutilizable por artículos y datasets mediante pivotes `article_tag` y `dataset_tag`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `tags` (`TBL-tags`) |
| Modelo | `Tag` (`MDL-Tag`) |
| Dominio | `DOM-shared` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `name` | string | No | — | |
| `slug` | string | No | — | Sin UNIQUE (`GAP-013`) |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

Ninguna saliente.

## Relaciones declaradas (`Tag`)

| REL-ID | Nombre | Tipo | Destino | FK / pivote |
|---|---|---|---|---|
| `REL-Tag-articles` | `articles` | BelongsToMany | `MDL-Article` | `article_tag` |
| `REL-Tag-datasets` | `datasets` | BelongsToMany | `MDL-Dataset` | `dataset_tag` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-article_tag` | `FK-article_tag.tag_id` | CASCADE | Sí (`REL-Tag-articles`) |
| `ENT-dataset_tag` | `FK-dataset_tag.tag_id` | CASCADE | Sí (`REL-Tag-datasets`) |

## Restricciones e índices

Ninguna propia. `IDX-article_tag-tag_id` y `IDX-dataset_tag-tag_id` pertenecen a los pivotes.

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-013` — `tags.slug` no tiene restricción UNIQUE y `tags` no tiene `deleted_at`: es la única entidad con `slug` sin unicidad, y borrar una etiqueta elimina físicamente sus pivotes por `CASCADE`.
- `GAP-030` — al no tener soft delete, su borrado sí dispara los `CASCADE` de los pivotes, a diferencia de `articles`/`datasets`.
- `[inferred]` `name` tampoco tiene unicidad; nada impide etiquetas duplicadas.
