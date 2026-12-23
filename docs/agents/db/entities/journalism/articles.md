---
id: ENT-article
type: entity
domain: DOM-journalism
table: TBL-articles
model: MDL-Article
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo Article)
verified_against_code: false
related: [ENT-user, ENT-category, ENT-media, ENT-tag, ENT-source, ENT-article_revision, ENT-article_comment, ENT-article_reaction]
---

# ENT-article — `articles`

**Resumen.** Artículo periodístico (noticia, crónica, opinión, fact-check, investigación) con autor, editor, categoría, portada, estado editorial y borrado lógico.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `articles` (`TBL-articles`) |
| Modelo | `Article` (`MDL-Article`) |
| Dominio | `DOM-journalism` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `author_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE |
| `editor_id` | foreign_id | Sí | — | FK → `users.id` NULL ON DELETE; INDEX |
| `category_id` | foreign_id | Sí | — | FK → `categories.id` NULL ON DELETE |
| `cover_media_id` | foreign_id | Sí | — | FK → `media.id` NULL ON DELETE; INDEX |
| `title` | string | No | — | |
| `slug` | string | No | — | UNIQUE parcial `CON-articles_slug_active_unique` (`slug`) WHERE `deleted_at IS NULL` |
| `excerpt` | text | Sí | — | |
| `body` | long_text | No | — | |
| `kind` | enum | No | `news` | `ENM-articles_kind` |
| `status` | enum | No | `draft` | `ENM-articles_status` |
| `published_at` | timestamp | Sí | — | |
| `hidden_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-articles.author_id` | `author_id` | `TBL-users.id` | RESTRICT | `IDX-articles-author_id_status` | No |
| `FK-articles.editor_id` | `editor_id` | `TBL-users.id` | NULL | INDEX en la columna; no figura en el bloque de índices (`GAP-035`) | Sí |
| `FK-articles.category_id` | `category_id` | `TBL-categories.id` | NULL | `IDX-articles-category_id_published_at` | Sí |
| `FK-articles.cover_media_id` | `cover_media_id` | `TBL-media.id` | NULL | INDEX en la columna; no figura en el bloque de índices (`GAP-035`) | Sí |

## Relaciones declaradas (`Article`)

| REL-ID | Nombre | Tipo | Destino | FK / pivote |
|---|---|---|---|---|
| `REL-Article-author` | `author` | BelongsTo | `MDL-User` | `articles.author_id` |
| `REL-Article-editor` | `editor` | BelongsTo, opcional | `MDL-User` | `articles.editor_id` |
| `REL-Article-category` | `category` | BelongsTo, opcional | `MDL-Category` | `articles.category_id` |
| `REL-Article-cover_media` | `cover_media` | BelongsTo, opcional | `MDL-Media` | `articles.cover_media_id` |
| `REL-Article-revisions` | `revisions` | HasMany | `MDL-ArticleRevision` | `article_revisions.article_id` |
| `REL-Article-comments` | `comments` | HasMany | `MDL-ArticleComment` | `article_comments.article_id` |
| `REL-Article-tags` | `tags` | BelongsToMany | `MDL-Tag` | pivote `article_tag` |
| `REL-Article-sources` | `sources` | HasMany | `MDL-ArticleSource` | `article_source.article_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-article_revision` | `FK-article_revisions.article_id` | CASCADE | Sí (`REL-Article-revisions`) |
| `ENT-article_comment` | `FK-article_comments.article_id` | CASCADE | Sí (`REL-Article-comments`) |
| `ENT-article_tag` | `FK-article_tag.article_id` | CASCADE | Sí (`REL-Article-tags`) |
| `ENT-article_source` | `FK-article_source.article_id` | CASCADE | Sí (`REL-Article-sources`) |
| `ENT-article_reaction` | `FK-article_reactions.article_id` | CASCADE | **No** → `GAP-005` |

Además, `reports` y `moderation_actions` pueden apuntar a un artículo mediante `target_type = 'article'` + `target_id` (sin FK, ver `GAP-016`).

## Restricciones e índices

- `CON-articles_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`
- `IDX-articles-status_published_at` — (`status`, `published_at`)
- `IDX-articles-author_id_status` — (`author_id`, `status`)
- `IDX-articles-category_id_published_at` — (`category_id`, `published_at`)

## Enumeraciones

- `ENM-articles_kind`: `news`, `chronicle`, `opinion`, `fact_check`, `investigation` (default `news`)
- `ENM-articles_status`: `draft`, `in_review`, `published`, `archived` (default `draft`)

## Vacíos y notas

- `GAP-005` — `Article` no declara `reactions` pese a `article_reactions.article_id`.
- `GAP-023` — dos patrones de N:M conviven: `tags` es `BelongsToMany` directo; `sources` es `HasMany` sobre el pivote `ArticleSource` (que sí tiene modelo, atributo `note` y relación `source`).
- `[inferred]` `hidden_at` parece marcar ocultamiento sin cambiar `status`; no hay FK ni relación con moderación.
- `[inferred]` `published_at` es independiente de `status`: el esquema no obliga a que `published` implique `published_at` no nulo.
- `[inferred]` No hay restricción de unicidad para `slug` sobre registros no borrados con `status = archived`; el parcial solo filtra por `deleted_at`.
- `GAP-035` — `editor_id` y `cover_media_id` figuran con INDEX en su columna pero no aparecen en el bloque de índices de la tabla.
