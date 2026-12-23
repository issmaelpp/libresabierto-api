---
id: ENT-article_source
type: pivot
domain: DOM-sources
table: TBL-article_source
model: MDL-ArticleSource
migration: MIG-2026_12_15_000003
status: declared
sources:
  - database/migrations/2026_12_15_000003_create_sources_tables.rs
  - src/models (Modelo ArticleSource)
verified_against_code: false
related: [ENT-article, ENT-source]
---

# ENT-article_source — `article_source`

**Resumen.** Vínculo N:M entre artículo y fuente con atributo `note`. A diferencia de otros pivotes, tiene modelo propio (`ArticleSource`).

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `article_source` (`TBL-article_source`) |
| Modelo | `ArticleSource` (`MDL-ArticleSource`) |
| Dominio | `DOM-sources` |
| Migración | `MIG-2026_12_15_000003` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `article_id` | foreign_id | No | — | FK → `articles.id` CASCADE ON DELETE |
| `source_id` | foreign_id | No | — | FK → `sources.id` CASCADE ON DELETE |
| `note` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-article_source.article_id` | `article_id` | `TBL-articles.id` | CASCADE | `CON-article_source-article_id_source_id` (primero) | No |
| `FK-article_source.source_id` | `source_id` | `TBL-sources.id` | CASCADE | `IDX-article_source-source_id` | No |

## Relaciones declaradas (`ArticleSource`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ArticleSource-article` | `article` | BelongsTo | `MDL-Article` | `article_source.article_id` |
| `REL-ArticleSource-source` | `source` | BelongsTo | `MDL-Source` | `article_source.source_id` |

Inversas: `REL-Article-sources` (`HasMany ArticleSource`) y `REL-Source-article_sources` (`HasMany ArticleSource`).

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-article_source-article_id_source_id` — UNIQUE (`article_id`, `source_id`)
- `IDX-article_source-source_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-023` — patrón dual de N:M: `Article.sources` es `HasMany ArticleSource` en lugar de `BelongsToMany Source`; para obtener fuentes de un artículo hay que atravesar `ArticleSource.source`.
- `GAP-030` — `CASCADE` en ambos extremos, pero `articles` y `sources` tienen soft delete: el vínculo sobrevive al borrado lógico.
- `[inferred]` `note` es texto libre para contextualizar la cita; no hay orden ni rol de la fuente.
