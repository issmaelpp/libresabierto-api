---
id: ENT-article_tag
type: pivot
domain: DOM-journalism
table: TBL-article_tag
model: none
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Article::tags BelongsToMany Tag)
verified_against_code: false
related: [ENT-article, ENT-tag]
---

# ENT-article_tag — `article_tag`

**Resumen.** Tabla pivote N:M entre `articles` y `tags`. Sin modelo propio; se resuelve con `Article.tags` / `Tag.articles` (`BelongsToMany`).

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `article_tag` (`TBL-article_tag`) |
| Modelo | ninguno (`GAP-015`) |
| Dominio | `DOM-journalism` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `article_id` | foreign_id | No | — | FK → `articles.id` CASCADE ON DELETE |
| `tag_id` | foreign_id | No | — | FK → `tags.id` CASCADE ON DELETE |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-article_tag.article_id` | `article_id` | `TBL-articles.id` | CASCADE | `CON-article_tag-article_id_tag_id` (primero) | No |
| `FK-article_tag.tag_id` | `tag_id` | `TBL-tags.id` | CASCADE | `IDX-article_tag-tag_id` | No |

## Relaciones declaradas

Declaradas en los extremos: `REL-Article-tags` (`Article`) y `REL-Tag-articles` (`Tag`), ambas `BelongsToMany` con pivote `article_tag`.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-article_tag-article_id_tag_id` — UNIQUE (`article_id`, `tag_id`)
- `IDX-article_tag-tag_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-015` — pivote puro sin modelo; si se necesita acceso directo, hay que crear el modelo o usar `BelongsToMany`.
- La tabla tiene `id` propio y `timestamps`, lo que sugiere que la fuente la generó como tabla estándar y no como pivote mínimo; el uso por `BelongsToMany` no requiere el `id` (`inferred`).
- `[inferred]` Sin soft delete: al borrar físicamente un artículo o etiqueta se eliminan las filas del pivote.
