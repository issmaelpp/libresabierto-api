---
id: GUIDE-delete-semantics
type: guide
status: derived
updated: 2026-12-23
---

# Receta: comportamiento de borrado

Distingue **borrado físico** (`DELETE`, dispara FKs) de **borrado lógico** (`UPDATE ... SET deleted_at`, no dispara nada — `GAP-030`).

## Tablas con soft delete (14)

`users`, `zones`, `media`, `categories`, `articles`, `article_comments`, `sources`, `organizations`, `datasets`, `information_requests`, `surveys`, `analyses`, `analysis_claims`, `analysis_comments`.

## Efecto de borrado físico por tabla padre

### `users`
- `survey_submissions.user_id` → **CASCADE** (y `survey_answers` por `CASCADE` de la submission). Excepción a la política general (`GAP-020`).
- `api_tokens.user_id` → **CASCADE**, otra excepción a la política general (`GAP-020`).
- `RESTRICT`: `media.uploader_id`, `articles.author_id`, `article_revisions.editor_id`, `article_comments.user_id`, `article_reactions.user_id`, `sources.created_by_id`, `dataset_versions.created_by_id`, `information_requests.requester_id`, `information_request_events.created_by_id`, `surveys.creator_id`, `analyses.author_id`, `analysis_claims.author_id`, `analysis_comments.user_id`, `reports.reporter_id`, `moderation_actions.moderator_id`, `claim_reviews.user_id`, `reputation_events.user_id`.
- `SET NULL`: `articles.editor_id`, `reports.resolved_by_id`.

### `zones`
- `SET NULL`: `users.zone_id`, `datasets.zone_id`, `surveys.zone_id`, `analyses.zone_id`.
- `RESTRICT`: `survey_answers.zone_id`.
- `zones.parent_id` → `SET NULL`.

### `articles`
- `CASCADE`: `article_revisions`, `article_comments`, `article_tag`, `article_source`, `article_reactions`.
- Sin efecto en `reports`/`moderation_actions` (referencias polimórficas sin FK, `GAP-016`).

### `article_comments` / `analysis_comments`
- `parent_id` → `CASCADE`: borrar un comentario físico borra toda su rama.
- `analysis_comments.analysis_id` → `CASCADE`.

### `sources`
- `CASCADE`: `article_source`.
- `RESTRICT`: `claim_source`.

### `organizations`
- `SET NULL`: `sources.organization_id`, `datasets.organization_id`.
- `RESTRICT`: `information_requests.organization_id`.
- `parent_id` → `SET NULL`.

### `licenses`
- `SET NULL`: `datasets.license_id`.

### `categories`
- `SET NULL`: `articles.category_id`, `datasets.category_id`.

### `tags`
- `CASCADE`: `article_tag`, `dataset_tag`.

### `media`
- `SET NULL`: `articles.cover_media_id`.

### `datasets`
- `CASCADE`: `dataset_versions` (y por encadenamiento `dataset_resources`, `dataset_tag` sobre el dataset).
- `RESTRICT` indirecto: si una versión está referenciada por `analysis_dataset_versions.dataset_version_id`, el borrado de la versión falla.

### `dataset_versions`
- `CASCADE`: `dataset_resources`.
- `RESTRICT`: `analysis_dataset_versions.dataset_version_id`, `dataset_versions.previous_version_id` (no se borra una versión referenciada como predecesora).

### `surveys`
- `CASCADE`: `survey_questions`, `survey_options` (por pregunta), `survey_submissions`, `survey_answers`, `analysis_surveys`.
- `survey_answers.option_id` → `RESTRICT` sobre `survey_options` (borrar una opción usada falla).

### `survey_submissions`
- `CASCADE`: `survey_answers`.

### `analysis_claims`
- `CASCADE`: `claim_source`, `claim_reviews`.

### `analyses`
- `CASCADE`: `analysis_claims` (y sus `CASCADE`), `analysis_visualizations`, `analysis_comments`, `analysis_dataset_versions`, `analysis_surveys`.

### `dataset_versions` como hijo de `datasets`
Ver arriba: `CASCADE` desde `datasets`.

### `reports`
- `SET NULL`: `moderation_actions.report_id`.

### `information_requests`
- `CASCADE`: `information_request_documents`, `information_request_events`.
- `SET NULL`: `datasets.information_request_id`.

## Qué NO se dispara con soft delete

Cualquier `deleted_at` en las 14 tablas padre deja intactas las filas hijas y no aplica `RESTRICT`. Si la lógica de la aplicación espera cascada o bloqueo, hay que implementarla en acciones/servicios o purgar manualmente. Confirmar en código (`GAP-030`).

## Comportamiento de `UPDATE`/`DELETE` masivo

No documentado en las fuentes; verificar si hay `observers` o acciones de dominio que sincronicen `deleted_at` en hijos.
