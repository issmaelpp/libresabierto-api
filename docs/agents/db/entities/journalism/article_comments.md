---
id: ENT-article_comment
type: entity
domain: DOM-journalism
table: TBL-article_comments
model: MDL-ArticleComment
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo ArticleComment)
verified_against_code: false
related: [ENT-article, ENT-user]
---

# ENT-article_comment — `article_comments`

**Resumen.** Comentario de un usuario sobre un artículo, con jerarquía `parent_id` y ocultamiento lógico.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `article_comments` (`TBL-article_comments`) |
| Modelo | `ArticleComment` (`MDL-ArticleComment`) |
| Dominio | `DOM-journalism` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `article_id` | foreign_id | No | — | FK → `articles.id` CASCADE ON DELETE |
| `user_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `parent_id` | foreign_id | Sí | — | FK → `article_comments.id` CASCADE ON DELETE |
| `body` | text | No | — | |
| `hidden_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-article_comments.article_id` | `article_id` | `TBL-articles.id` | CASCADE | `IDX-article_comments-article_id_created_at` | No |
| `FK-article_comments.user_id` | `user_id` | `TBL-users.id` | RESTRICT | `IDX-article_comments-user_id` | No |
| `FK-article_comments.parent_id` | `parent_id` | `TBL-article_comments.id` | CASCADE | `IDX-article_comments-parent_id_created_at` | Sí |

## Relaciones declaradas (`ArticleComment`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ArticleComment-article` | `article` | BelongsTo | `MDL-Article` | `article_comments.article_id` |
| `REL-ArticleComment-user` | `user` | BelongsTo | `MDL-User` | `article_comments.user_id` |
| `REL-ArticleComment-parent` | `parent` | BelongsTo, opcional | `MDL-ArticleComment` | `article_comments.parent_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-article_comment` | `FK-article_comments.parent_id` | CASCADE | **No** (no declara `children`) → `GAP-009` |

## Restricciones e índices

- `IDX-article_comments-user_id`
- `IDX-article_comments-article_id_created_at` — (`article_id`, `created_at`)
- `IDX-article_comments-parent_id_created_at` — (`parent_id`, `created_at`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-009` — `ArticleComment` no declara `children`/`replies` pese a la autorreferencia `parent_id`.
- `GAP-030` — `article_id` es `CASCADE` con `articles` soft delete: las comentarios sobreviven al borrado lógico del artículo.
- `[inferred]` `parent_id` `CASCADE` combinado con `deleted_at` del propio comentario: borrar físicamente un comentario padre borra físicamente toda la rama, aunque estén marcados con `deleted_at`.
- `[inferred]` `hidden_at` es independiente de `deleted_at`; no hay relación declarada con moderación (`GAP-016`).
