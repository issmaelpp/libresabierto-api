---
id: DB-overview
type: reference
status: derived
updated: 2026-12-23
---

# Visión general del esquema

## Cifras

| Métrica | Valor |
|---|---|
| Migraciones | 14 |
| Tablas | 45 |
| Modelos documentados | 36 |
| Tablas sin modelo | 9 (7 de framework + `article_tag`, `dataset_tag`) |
| Columnas FK | 70 |
| Relaciones declaradas en modelos | 100 |
| Enums | 28 |
| Tablas con soft delete | 14 |

Los conteos son `derived`: surgen de contar las definiciones presentes en las fuentes.

## Cronología de migraciones

| MIG | Archivo | Aporta |
|---|---|---|
| `MIG-0001_01_01_000000` | `0001_01_01_000000_create_users_table.rs` | `users`, `sessions` |
| `MIG-0001_01_01_000001` | `0001_01_01_000001_create_cache_table.rs` | `cache`, `cache_locks` |
| `MIG-0001_01_01_000002` | `0001_01_01_000002_create_jobs_table.rs` | `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` |
| `MIG-2026_12_15_000001` | `2026_12_15_000001_create_zones_and_extend_users.rs` | `zones`; extiende `users` |
| `MIG-2026_12_15_000002` | `2026_12_15_000002_create_journalism_tables.rs` | `media`, `categories`, `tags`, `articles`, `article_revisions`, `article_tag`, `article_comments`, `article_reactions` |
| `MIG-2026_12_15_000003` | `2026_12_15_000003_create_sources_tables.rs` | `sources`, `article_source` |
| `MIG-2026_12_15_000004` | `2026_12_15_000004_create_open_data_tables.rs` | `organizations`, `licenses`, `datasets`, `dataset_versions`, `dataset_resources`, `dataset_tag`; extiende `sources` |
| `MIG-2026_12_15_000005` | `2026_12_15_000005_create_information_requests_tables.rs` | `information_requests`, `information_request_documents`, `information_request_events` |
| `MIG-2026_12_15_000006` | `2026_12_15_000006_create_survey_tables.rs` | `surveys`, `survey_questions`, `survey_options`, `survey_submissions`, `survey_answers` |
| `MIG-2026_12_15_000007` | `2026_12_15_000007_create_analysis_tables.rs` | `analyses`, `analysis_claims`, `analysis_visualizations`, `analysis_comments` |
| `MIG-2026_12_15_000008` | `2026_12_15_000008_create_moderation_tables.rs` | `reports`, `moderation_actions` |
| `MIG-2026_12_15_000009` | `2026_12_15_000009_create_reproducibility_and_audit_tables.rs` | `analysis_dataset_versions`, `analysis_surveys`, `claim_source`, `claim_reviews`, `reputation_events`; extiende `datasets` |
| `MIG-2026_12_15_000010` | `2026_12_15_000010_create_api_tokens.rs` | `api_tokens` |
| `MIG-2026_12_15_000011` | `2026_12_15_000011_add_lineage_to_dataset_versions.rs` | extiende `dataset_versions` |

Tablas extendidas por migraciones posteriores: `users` (`MIG-2026_12_15_000001`), `sources` (`MIG-2026_12_15_000004`), `datasets` (`MIG-2026_12_15_000009`), `dataset_versions` (`MIG-2026_12_15_000011`).

## Patrones del esquema

### Soft delete
14 tablas tienen `deleted_at`: `users`, `zones`, `media`, `categories`, `articles`, `article_comments`, `sources`, `organizations`, `datasets`, `information_requests`, `surveys`, `analyses`, `analysis_claims`, `analysis_comments`.

Las tablas hijas de contenido (revisiones, reacciones, pivotes, versiones, recursos, eventos, respuestas) **no** tienen soft delete: se borran físicamente en cascada.

Consecuencia `[inferred]`: una FK `ON DELETE SET NULL` no se dispara con un borrado lógico. Ver `GAP-030`.

### Slugs con unicidad parcial
Siete tablas usan `UNIQUE (slug) WHERE deleted_at IS NULL` para permitir reutilizar el slug de un registro borrado lógicamente:

| Tabla | Restricción |
|---|---|
| `zones` | `zones_slug_active_unique` |
| `organizations` | `organizations_slug_active_unique` |
| `categories` | `categories_slug_active_unique` + UNIQUE de columna (ver `GAP-018`) |
| `articles` | `articles_slug_active_unique` |
| `datasets` | `datasets_slug_active_unique` |
| `surveys` | `surveys_slug_active_unique` |
| `analyses` | `analyses_slug_active_unique` |

`tags` no tiene unicidad de `slug` ni soft delete (ver `GAP-013`).

### Política de `ON DELETE`
| Política | Uso | Ejemplos |
|---|---|---|
| `RESTRICT` | Autoría, propiedad y referencias que no deben perderse | `articles.author_id`, `datasets.owner_id`, `sources.created_by_id` |
| `CASCADE` | Contenido hijo que no tiene sentido sin el padre | `article_revisions.article_id`, `survey_answers.submission_id`, `article_tag.*` |
| `SET NULL` (`NULL ON DELETE`) | Referencia opcional | `articles.editor_id`, `datasets.license_id`, `users.zone_id` |

Excepción relevante: `survey_submissions.user_id` es `CASCADE`, mientras ninguna otra FK a `users` usa `CASCADE` (las demás son `RESTRICT` o `NULL ON DELETE`; ver `GAP-020`).

### Tablas pivote
Siete tablas intermedias: `article_tag`, `dataset_tag` (pivote puro), `article_source`, `analysis_dataset_versions`, `analysis_surveys`, `claim_source`, `claim_reviews` (pivote con atributos). Detalle en `db/relations/pivots.md`.

### Referencias polimórficas
Tres tablas usan par `*_type` + `*_id` sin relación `morph` declarada: `reports`, `moderation_actions`, `reputation_events`. Detalle en `db/relations/polymorphic.md`.

### Tablas de framework
`cache`, `cache_locks`, `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` provienen de macros de `laravel-rust` (`cache::tables!()`, `queue::tables!()`). No tienen modelo ni relaciones de dominio. Columnas no verificadas contra el framework (ver `GAP-033`).

## Navegación

- Por entidad: `db/entities/index.md`
- Por dominio: `db/domains/index.md`
- Por migración: `db/migrations/index.md`
- Por relación declarada: `db/relations/matrix.md`
- Por FK del esquema: `db/relations/fk-graph.md`
- Por enum: `db/enums.md`
- Por restricción: `db/constraints.md`
