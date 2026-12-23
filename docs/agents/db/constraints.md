---
id: DB-constraints
type: reference
status: declared
updated: 2026-12-23
---

# Restricciones e índices

Registro completo de PRIMARY KEY, UNIQUE, UNIQUE parciales, CHECK e índices.

Convención: las restricciones con nombre en la fuente conservan su nombre (`CON-<nombre>`). Las que no tienen nombre reciben un ID `derived` con el patrón `CON-<tabla>-<columnas>` / `IDX-<tabla>-<columnas>`. Los índices sin nombre se derivan igual (ver `GAP-034`).

## Claves primarias

| Tabla | PK | Tipo |
|---|---|---|
| `users` | `id` | bigint autoincremental `[inferred]` |
| `sessions` | `id` | string |
| `cache` | `key` | string |
| `cache_locks` | `key` | string |
| `jobs` | `id` | bigint autoincremental |
| `failed_jobs` | `id` | bigint autoincremental |
| `job_batches` | `id` | string(36) |
| `job_batch_jobs` | (`batch_id`, `job_id`) | compuesta |
| Resto de tablas de dominio (37) | `id` | bigint autoincremental `[inferred]` |

## UNIQUE con nombre (parciales)

| CON-ID | Tabla | Columnas | Condición |
|---|---|---|---|
| `CON-zones_slug_active_unique` | `zones` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-organizations_slug_active_unique` | `organizations` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-categories_slug_active_unique` | `categories` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-articles_slug_active_unique` | `articles` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-datasets_slug_active_unique` | `datasets` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-surveys_slug_active_unique` | `surveys` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-analyses_slug_active_unique` | `analyses` | `slug` | `WHERE deleted_at IS NULL` |
| `CON-survey_answers_submission_question_optionless_unique` | `survey_answers` | (`submission_id`, `question_id`) | `WHERE option_id IS NULL` |

## UNIQUE de columna

| CON-ID | Tabla | Columna |
|---|---|---|
| `CON-users-email` | `users` | `email` |
| `CON-users-username` | `users` | `username` |
| `CON-categories-slug` | `categories` | `slug` (además del parcial, ver `GAP-018`) |
| `CON-licenses-spdx_id` | `licenses` | `spdx_id` |
| `CON-failed_jobs-job_id` | `failed_jobs` | `job_id` |

## UNIQUE compuestas

| CON-ID | Tabla | Columnas | Nota |
|---|---|---|---|
| `CON-article_tag-article_id_tag_id` | `article_tag` | (`article_id`, `tag_id`) | |
| `CON-article_reactions-article_id_user_id_kind` | `article_reactions` | (`article_id`, `user_id`, `kind`) | Un usuario puede reaccionar una vez por tipo |
| `CON-article_source-article_id_source_id` | `article_source` | (`article_id`, `source_id`) | |
| `CON-dataset_versions-dataset_id_version_label` | `dataset_versions` | (`dataset_id`, `version_label`) | |
| `CON-dataset_tag-dataset_id_tag_id` | `dataset_tag` | (`dataset_id`, `tag_id`) | |
| `CON-survey_submissions-survey_id_user_id` | `survey_submissions` | (`survey_id`, `user_id`) | |
| `CON-survey_submissions-survey_id_participant_hash` | `survey_submissions` | (`survey_id`, `participant_hash`) | |
| `CON-survey_answers-submission_id_question_id_option_id` | `survey_answers` | (`submission_id`, `question_id`, `option_id`) | |
| `CON-analysis_dataset_versions-analysis_id_dataset_version_id` | `analysis_dataset_versions` | (`analysis_id`, `dataset_version_id`) | |
| `CON-analysis_surveys-analysis_id_survey_id` | `analysis_surveys` | (`analysis_id`, `survey_id`) | |
| `CON-claim_source-claim_id_source_id` | `claim_source` | (`claim_id`, `source_id`) | |
| `CON-claim_reviews-claim_id_user_id` | `claim_reviews` | (`claim_id`, `user_id`) | |
| `CON-reports-reporter_id_target_type_target_id` | `reports` | (`reporter_id`, `target_type`, `target_id`) | Impide reportar dos veces el mismo objetivo (ver `GAP-021`) |

## CHECK

| CON-ID | Tabla | Expresión |
|---|---|---|
| `CON-survey_submissions_identity_check` | `survey_submissions` | `(user_id IS NOT NULL AND participant_hash IS NULL) OR (user_id IS NULL AND participant_hash IS NOT NULL)` |

Significado `[inferred]`: cada submission es identificada **o** por usuario autenticado **o** por hash de participante anónimo, nunca por ambos ni por ninguno.

## Índices

### `users`
`IDX-users-role_zone_id` (`role`, `zone_id`)

### `sessions`
`IDX-sessions-user_id` · `IDX-sessions-last_activity`

### `cache` / `cache_locks`
`IDX-cache-expiration` · `IDX-cache_locks-expiration`

### `jobs` / `failed_jobs`
`IDX-jobs-queue_id` (`queue`, `id`) · `IDX-failed_jobs-connection_queue_failed_at` (`connection`, `queue`, `failed_at`)

### `zones`
`IDX-zones-parent_id` · `IDX-zones-name_deleted_at` (`name`, `deleted_at`)

### `media`
`IDX-media-uploader_id`

### `articles`
`IDX-articles-status_published_at` (`status`, `published_at`) · `IDX-articles-author_id_status` (`author_id`, `status`) · `IDX-articles-category_id_published_at` (`category_id`, `published_at`)

### `article_revisions`
`IDX-article_revisions-editor_id` · `IDX-article_revisions-article_id_created_at` (`article_id`, `created_at`)

### `article_tag`
`IDX-article_tag-tag_id`

### `article_comments`
`IDX-article_comments-user_id` · `IDX-article_comments-article_id_created_at` (`article_id`, `created_at`) · `IDX-article_comments-parent_id_created_at` (`parent_id`, `created_at`)

### `article_reactions`
`IDX-article_reactions-user_id`

### `sources`
`IDX-sources-created_by_id` · `IDX-sources-kind_published_at` (`kind`, `published_at`) · `IDX-sources-organization_id`

### `article_source`
`IDX-article_source-source_id`

### `organizations`
`IDX-organizations-parent_id`

### `datasets`
`IDX-datasets-owner_id` · `IDX-datasets-license_id` · `IDX-datasets-category_id` · `IDX-datasets-status_published_at` (`status`, `published_at`) · `IDX-datasets-organization_id_status` (`organization_id`, `status`) · `IDX-datasets-zone_id_status` (`zone_id`, `status`) · `IDX-datasets-information_request_id`

### `dataset_versions`
`IDX-dataset_versions-created_by_id` · `IDX-dataset_versions-dataset_id_published_at` (`dataset_id`, `published_at`) · `IDX-dataset_versions-previous_version_id`

### `dataset_resources`
`IDX-dataset_resources-dataset_version_id_format` (`dataset_version_id`, `format`)

### `dataset_tag`
`IDX-dataset_tag-tag_id`

### `information_requests`
`IDX-information_requests-status_submitted_at` (`status`, `submitted_at`) · `IDX-information_requests-organization_id_status` (`organization_id`, `status`) · `IDX-information_requests-requester_id_created_at` (`requester_id`, `created_at`)

### `information_request_documents`
`IDX-information_request_documents-information_request_id_received_at` (`information_request_id`, `received_at`)

### `information_request_events`
`IDX-information_request_events-created_by_id` · `IDX-information_request_events-information_request_id_occurred_at` (`information_request_id`, `occurred_at`)

### `surveys`
`IDX-surveys-creator_id` · `IDX-surveys-status_starts_at_ends_at` (`status`, `starts_at`, `ends_at`) · `IDX-surveys-zone_id_status` (`zone_id`, `status`)

### `survey_questions`
`IDX-survey_questions-survey_id_position` (`survey_id`, `position`)

### `survey_options`
`IDX-survey_options-question_id_position` (`question_id`, `position`)

### `survey_submissions`
`IDX-survey_submissions-user_id` · `IDX-survey_submissions-survey_id_submitted_at` (`survey_id`, `submitted_at`)

### `survey_answers`
`IDX-survey_answers-zone_id` · `IDX-survey_answers-question_id_option_id` (`question_id`, `option_id`)

### `analyses`
`IDX-analyses-author_id` · `IDX-analyses-zone_id` · `IDX-analyses-status_published_at` (`status`, `published_at`)

### `analysis_claims`
`IDX-analysis_claims-author_id` · `IDX-analysis_claims-analysis_id_kind_status` (`analysis_id`, `kind`, `status`)

### `analysis_visualizations`
`IDX-analysis_visualizations-analysis_id_created_at` (`analysis_id`, `created_at`)

### `analysis_comments`
`IDX-analysis_comments-user_id` · `IDX-analysis_comments-analysis_id_created_at` (`analysis_id`, `created_at`)

### `reports`
`IDX-reports-resolved_by_id` · `IDX-reports-status_created_at` (`status`, `created_at`) · `IDX-reports-target_type_target_id` (`target_type`, `target_id`)

### `moderation_actions`
`IDX-moderation_actions-report_id` · `IDX-moderation_actions-moderator_id_created_at` (`moderator_id`, `created_at`) · `IDX-moderation_actions-target_type_target_id` (`target_type`, `target_id`)

### `analysis_dataset_versions`
`IDX-analysis_dataset_versions-dataset_version_id`

### `analysis_surveys`
`IDX-analysis_surveys-survey_id`

### `claim_source`
`IDX-claim_source-source_id`

### `claim_reviews`
`IDX-claim_reviews-user_id`

### `reputation_events`
`IDX-reputation_events-user_id_created_at` (`user_id`, `created_at`)

### `api_tokens`
`IDX-api_tokens-user_id_revoked_at` (`user_id`, `revoked_at`) · `IDX-api_tokens-expires_at`

> Los `IDX-` asignados a columnas que la fuente marca solo con `INDEX` en la fila (sin bloque de índices al final de la tabla) son derivados y su existencia individual no está confirmada (`GAP-035`).

## Columnas FK sin índice individual

Algunas columnas FK no tienen un índice individual explícito; solo aparecen como primera columna de índices compuestos:

- `articles.category_id` → `IDX-articles-category_id_published_at`
- `datasets.organization_id` → `IDX-datasets-organization_id_status`
- `datasets.zone_id` → `IDX-datasets-zone_id_status`

El resto de columnas FK tiene al menos un índice listado (individual o compuesto) en este catálogo; si el índice proviene solo de la marca `INDEX` en la columna, su existencia individual queda bajo `GAP-035`. No asumas índices adicionales.
