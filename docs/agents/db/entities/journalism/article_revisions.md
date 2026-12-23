---
id: ENT-article_revision
type: entity
domain: DOM-journalism
table: TBL-article_revisions
model: MDL-ArticleRevision
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo ArticleRevision)
verified_against_code: false
related: [ENT-article, ENT-user]
---

# ENT-article_revision — `article_revisions`

**Resumen.** Versión histórica de un artículo con resumen de cambio y marca de corrección.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `article_revisions` (`TBL-article_revisions`) |
| Modelo | `ArticleRevision` (`MDL-ArticleRevision`) |
| Dominio | `DOM-journalism` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `article_id` | foreign_id | No | — | FK → `articles.id` CASCADE ON DELETE |
| `editor_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `title` | string | No | — | |
| `body` | long_text | No | — | |
| `change_summary` | text | Sí | — | |
| `is_correction` | boolean | No | `false` | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-article_revisions.article_id` | `article_id` | `TBL-articles.id` | CASCADE | `IDX-article_revisions-article_id_created_at` | No |
| `FK-article_revisions.editor_id` | `editor_id` | `TBL-users.id` | RESTRICT | `IDX-article_revisions-editor_id` | No |

## Relaciones declaradas (`ArticleRevision`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ArticleRevision-article` | `article` | BelongsTo | `MDL-Article` | `article_revisions.article_id` |
| `REL-ArticleRevision-editor` | `editor` | BelongsTo | `MDL-User` | `article_revisions.editor_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-article_revisions-editor_id`
- `IDX-article_revisions-article_id_created_at` — (`article_id`, `created_at`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-001` — `User` no declara `article_revisions` (por `editor_id`).
- `GAP-030` — `article_id` es `CASCADE` pero `articles` usa soft delete: borrar lógicamente un artículo no borra sus revisiones.
- `[inferred]` `is_correction` distingue correcciones de revisiones ordinarias; no hay restricción que lo relacione con `change_summary`.
