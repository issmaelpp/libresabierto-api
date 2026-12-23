---
id: DB-migrations-index
type: index
status: declared
updated: 2026-12-23
---

# Ledger de migraciones

14 migraciones en `database/migrations/`. Cada `MIG-` documenta qué crea, qué altera y con qué restricciones.

| MIG-ID | Archivo | Crea | Altera | Notas |
|---|---|---|---|---|
| `MIG-0001_01_01_000000` | `0001_01_01_000000_create_users_table.rs` | `users`, `sessions` | — | Base de identidad |
| `MIG-0001_01_01_000001` | `0001_01_01_000001_create_cache_table.rs` | `cache`, `cache_locks` | — | Macro `laravel::cache::tables!()` |
| `MIG-0001_01_01_000002` | `0001_01_01_000002_create_jobs_table.rs` | `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` | — | Macro `laravel::queue::tables!()` |
| `MIG-2026_12_15_000001` | `2026_12_15_000001_create_zones_and_extend_users.rs` | `zones` | `users` | Agrega perfil, rol, zona, suspensión y soft delete |
| `MIG-2026_12_15_000002` | `2026_12_15_000002_create_journalism_tables.rs` | `media`, `categories`, `tags`, `articles`, `article_revisions`, `article_tag`, `article_comments`, `article_reactions` | — | Dominio periodístico |
| `MIG-2026_12_15_000003` | `2026_12_15_000003_create_sources_tables.rs` | `sources`, `article_source` | — | Fuentes documentales |
| `MIG-2026_12_15_000004` | `2026_12_15_000004_create_open_data_tables.rs` | `organizations`, `licenses`, `datasets`, `dataset_versions`, `dataset_resources`, `dataset_tag` | `sources` | Agrega `organization_id` |
| `MIG-2026_12_15_000005` | `2026_12_15_000005_create_information_requests_tables.rs` | `information_requests`, `information_request_documents`, `information_request_events` | — | Pedidos de información |
| `MIG-2026_12_15_000006` | `2026_12_15_000006_create_survey_tables.rs` | `surveys`, `survey_questions`, `survey_options`, `survey_submissions`, `survey_answers` | — | Encuestas |
| `MIG-2026_12_15_000007` | `2026_12_15_000007_create_analysis_tables.rs` | `analyses`, `analysis_claims`, `analysis_visualizations`, `analysis_comments` | — | Análisis y claims |
| `MIG-2026_12_15_000008` | `2026_12_15_000008_create_moderation_tables.rs` | `reports`, `moderation_actions` | — | Moderación y reportes |
| `MIG-2026_12_15_000009` | `2026_12_15_000009_create_reproducibility_and_audit_tables.rs` | `analysis_dataset_versions`, `analysis_surveys`, `claim_source`, `claim_reviews`, `reputation_events` | `datasets` | Reproducibilidad, auditoría y reputación |
| `MIG-2026_12_15_000010` | `2026_12_15_000010_create_api_tokens.rs` | `api_tokens` | — | Tokens personales de API con expiración y revocación |
| `MIG-2026_12_15_000011` | `2026_12_15_000011_add_lineage_to_dataset_versions.rs` | — | `dataset_versions` | Agrega `previous_version_id` para linaje de versiones |

## Orden de dependencias

`users` debe existir antes que `articles`, `sources`, `datasets`, `information_requests`, `surveys`, `analyses`, `reports`, `reputation_events`, `api_tokens`.
`zones` antes que `users.zone_id`, `datasets`, `surveys`, `analyses`, `survey_answers`.
`organizations` antes que `sources.organization_id`, `datasets`, `information_requests` (misma migración, `MIG-2026_12_15_000004` / `000005`).
`information_requests` antes que `datasets.information_request_id` (`MIG-2026_12_15_000009`).
`sources` antes que `article_source` (misma migración `000003`) y `claim_source` (`000009`).
`dataset_versions` antes que `analysis_dataset_versions` (`000009`).
`surveys` antes que `analysis_surveys` (`000009`).
`analyses` antes que `analysis_claims`, `analysis_dataset_versions`, `analysis_surveys` (`000007`, `000009`).
`dataset_versions` antes que `dataset_versions.previous_version_id` (`000011`).

## Dependencias internas no verificadas

Dentro de una misma migración el orden exacto de creación de tablas no se conoce desde las fuentes. Asumir que `organizations` se crea antes que `datasets` y `sources` se altera es `inferred`; verificar en el archivo `.rs` antes de reordenar (ver `GAP-031`).

## Tablas extendidas — índice rápido

| Tabla | Migración de creación | Extensión |
|---|---|---|
| `users` | `MIG-0001_01_01_000000` | `MIG-2026_12_15_000001` |
| `sources` | `MIG-2026_12_15_000003` | `MIG-2026_12_15_000004` |
| `datasets` | `MIG-2026_12_15_000004` | `MIG-2026_12_15_000009` |
| `dataset_versions` | `MIG-2026_12_15_000004` | `MIG-2026_12_15_000011` |
