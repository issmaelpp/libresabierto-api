---
id: ENT-source
type: entity
domain: DOM-sources
table: TBL-sources
model: MDL-Source
migration: MIG-2026_12_15_000003
status: declared
sources:
  - database/migrations/2026_12_15_000003_create_sources_tables.rs
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - src/models (Modelo Source)
verified_against_code: false
related: [ENT-user, ENT-organization, ENT-article_source, ENT-claim_source]
---

# ENT-source — `sources`

**Resumen.** Fuente documental o de información (oficial, documento oficial, medio, académica, registro ciudadano, dataset, otra). Extendida con `organization_id` en `MIG-2026_12_15_000004`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `sources` (`TBL-sources`) |
| Modelo | `Source` (`MDL-Source`) |
| Dominio | `DOM-sources` |
| Migración original | `MIG-2026_12_15_000003` |
| Extensión | `MIG-2026_12_15_000004` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK | Origen |
|---|---|---|---|---|---|
| `id` | id (PK) | No | — | PK | `MIG-2026_12_15_000003` |
| `created_by_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX | `MIG-2026_12_15_000003` |
| `title` | string | No | — | | `MIG-2026_12_15_000003` |
| `publisher` | string | Sí | — | | `MIG-2026_12_15_000003` |
| `url` | string | Sí | — | | `MIG-2026_12_15_000003` |
| `archived_url` | string | Sí | — | | `MIG-2026_12_15_000003` |
| `storage_path` | string | Sí | — | | `MIG-2026_12_15_000003` |
| `kind` | enum | No | — | `ENM-sources_kind` (sin default, `GAP-022`) | `MIG-2026_12_15_000003` |
| `description` | text | Sí | — | | `MIG-2026_12_15_000003` |
| `published_at` | timestamp | Sí | — | | `MIG-2026_12_15_000003` |
| `retrieved_at` | timestamp | Sí | — | | `MIG-2026_12_15_000003` |
| `created_at` | timestamp | Sí | — | `timestamps()` | `MIG-2026_12_15_000003` |
| `updated_at` | timestamp | Sí | — | `timestamps()` | `MIG-2026_12_15_000003` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` | `MIG-2026_12_15_000003` |
| `organization_id` | foreign_id | Sí | — | FK → `organizations.id` NULL ON DELETE; INDEX | `MIG-2026_12_15_000004` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-sources.created_by_id` | `created_by_id` | `TBL-users.id` | RESTRICT | INDEX en columna (`GAP-035`) | No |
| `FK-sources.organization_id` | `organization_id` | `TBL-organizations.id` | NULL | INDEX en columna (`GAP-035`) | Sí |

## Relaciones declaradas (`Source`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Source-created_by` | `created_by` | BelongsTo | `MDL-User` | `sources.created_by_id` |
| `REL-Source-organization` | `organization` | BelongsTo, opcional | `MDL-Organization` | `sources.organization_id` |
| `REL-Source-article_sources` | `article_sources` | HasMany | `MDL-ArticleSource` | `article_source.source_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-sources.created_by_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-organization` | `FK-sources.organization_id` | NULL | **No** → `GAP-006` |
| `ENT-article_source` | `FK-article_source.source_id` | CASCADE | Sí (`REL-Source-article_sources`) |
| `ENT-claim_source` | `FK-claim_source.source_id` | RESTRICT | **No** → `GAP-011` |

## Restricciones e índices

- `IDX-sources-kind_published_at` — (`kind`, `published_at`)
- INDEX de columna en `created_by_id` y `organization_id` (`GAP-035`)

## Enumeraciones

- `ENM-sources_kind`: `official`, `official_document`, `news_media`, `academic`, `citizen_record`, `dataset`, `other` (sin default)

## Vacíos y notas

- `GAP-011` — `Source` no declara `claim_sources` pese a `claim_source.source_id`.
- `GAP-022` — `sources.kind` es el único enum `NOT NULL` sin default en la fuente.
- `GAP-030` — `article_source.source_id` y `claim_source.source_id` son `CASCADE`/`RESTRICT` ante borrado físico; `sources` tiene soft delete, por lo que no se disparan.
- `GAP-032` — `sources` admite `url`, `archived_url` y `storage_path` todos nulos: no hay invariante de "al menos una ubicación" en el esquema.
- `[inferred]` `archived_url` sugiere copia web (p. ej. archivo externo); no hay validación de formato de URL.
