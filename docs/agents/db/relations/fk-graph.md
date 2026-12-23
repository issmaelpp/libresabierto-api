---
id: DB-relations-fk-graph
type: reference
status: derived
updated: 2026-12-23
---

# Grafo de claves foráneas

70 columnas FK en el esquema. Ordenado por tabla hija. "Inversa declarada" indica si el modelo padre declara una relación hacia la hija; si no, enlaza al `GAP-`.

Para "¿qué tablas dependen de `X`?", filtrar por columna **Padre**.

| FK-ID | Hija | Columna | Padre | ON DELETE | Nulable | Índice | Inversa declarada |
|---|---|---|---|---|---|---|---|
| `FK-media.uploader_id` | `media` | `uploader_id` | `users` | RESTRICT | No | `IDX-media-uploader_id` | No → `GAP-001` |
| `FK-users.zone_id` | `users` | `zone_id` | `zones` | NULL | Sí | `IDX-users-role_zone_id` | Sí (`REL-Zone-users`) |
| `FK-zones.parent_id` | `zones` | `parent_id` | `zones` | NULL | Sí | `IDX-zones-parent_id` | Sí (`REL-Zone-children`) |
| `FK-articles.author_id` | `articles` | `author_id` | `users` | RESTRICT | No | `IDX-articles-author_id_status` | Sí (`REL-User-articles`) |
| `FK-articles.editor_id` | `articles` | `editor_id` | `users` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-001` |
| `FK-articles.category_id` | `articles` | `category_id` | `categories` | NULL | Sí | `IDX-articles-category_id_published_at` | Sí (`REL-Category-articles`) |
| `FK-articles.cover_media_id` | `articles` | `cover_media_id` | `media` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-004` |
| `FK-article_revisions.article_id` | `article_revisions` | `article_id` | `articles` | CASCADE | No | `IDX-article_revisions-article_id_created_at` | Sí (`REL-Article-revisions`) |
| `FK-article_revisions.editor_id` | `article_revisions` | `editor_id` | `users` | RESTRICT | No | `IDX-article_revisions-editor_id` | No → `GAP-001` |
| `FK-article_tag.article_id` | `article_tag` | `article_id` | `articles` | CASCADE | No | `CON-article_tag-article_id_tag_id` | Sí (`REL-Article-tags`) |
| `FK-article_tag.tag_id` | `article_tag` | `tag_id` | `tags` | CASCADE | No | `IDX-article_tag-tag_id` | Sí (`REL-Tag-articles`) |
| `FK-article_comments.article_id` | `article_comments` | `article_id` | `articles` | CASCADE | No | `IDX-article_comments-article_id_created_at` | Sí (`REL-Article-comments`) |
| `FK-article_comments.user_id` | `article_comments` | `user_id` | `users` | RESTRICT | No | `IDX-article_comments-user_id` | No → `GAP-001` |
| `FK-article_comments.parent_id` | `article_comments` | `parent_id` | `article_comments` | CASCADE | Sí | `IDX-article_comments-parent_id_created_at` | No → `GAP-009` |
| `FK-article_reactions.article_id` | `article_reactions` | `article_id` | `articles` | CASCADE | No | `CON-article_reactions-article_id_user_id_kind` | No → `GAP-005` |
| `FK-article_reactions.user_id` | `article_reactions` | `user_id` | `users` | RESTRICT | No | `IDX-article_reactions-user_id` | No → `GAP-001` |
| `FK-sources.created_by_id` | `sources` | `created_by_id` | `users` | RESTRICT | No | INDEX en columna (`GAP-035`) | No → `GAP-001` |
| `FK-sources.organization_id` | `sources` | `organization_id` | `organizations` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-006` |
| `FK-article_source.article_id` | `article_source` | `article_id` | `articles` | CASCADE | No | `CON-article_source-article_id_source_id` | Sí (`REL-Article-sources`) |
| `FK-article_source.source_id` | `article_source` | `source_id` | `sources` | CASCADE | No | `IDX-article_source-source_id` | Sí (`REL-Source-article_sources`) |
| `FK-api_tokens.user_id` | `api_tokens` | `user_id` | `users` | CASCADE | No | `IDX-api_tokens-user_id_revoked_at` | No → `GAP-001` |
| `FK-organizations.parent_id` | `organizations` | `parent_id` | `organizations` | NULL | Sí | `IDX-organizations-parent_id` | Sí (`REL-Organization-parent`); falta `children` → `GAP-006` |
| `FK-datasets.owner_id` | `datasets` | `owner_id` | `users` | RESTRICT | No | INDEX en columna (`GAP-035`) | Sí (`REL-User-datasets`) |
| `FK-datasets.organization_id` | `datasets` | `organization_id` | `organizations` | NULL | Sí | INDEX en columna (`GAP-035`) | Sí (`REL-Organization-datasets`) |
| `FK-datasets.license_id` | `datasets` | `license_id` | `licenses` | NULL | Sí | INDEX en columna (`GAP-035`) | Sí (`REL-License-datasets`) |
| `FK-datasets.zone_id` | `datasets` | `zone_id` | `zones` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-003` |
| `FK-datasets.category_id` | `datasets` | `category_id` | `categories` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-002` |
| `FK-datasets.information_request_id` | `datasets` | `information_request_id` | `information_requests` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-007` |
| `FK-dataset_versions.dataset_id` | `dataset_versions` | `dataset_id` | `datasets` | CASCADE | No | `CON-dataset_versions-dataset_id_version_label` | Sí (`REL-Dataset-versions`) |
| `FK-dataset_versions.created_by_id` | `dataset_versions` | `created_by_id` | `users` | RESTRICT | No | `IDX-dataset_versions-created_by_id` | No → `GAP-001` |
| `FK-dataset_versions.previous_version_id` | `dataset_versions` | `previous_version_id` | `dataset_versions` | RESTRICT | Sí | `IDX-dataset_versions-previous_version_id` | Sí (`REL-DatasetVersion-next_versions`) |
| `FK-dataset_resources.dataset_version_id` | `dataset_resources` | `dataset_version_id` | `dataset_versions` | CASCADE | No | `IDX-dataset_resources-dataset_version_id_format` | Sí (`REL-DatasetVersion-resources`) |
| `FK-dataset_tag.dataset_id` | `dataset_tag` | `dataset_id` | `datasets` | CASCADE | No | `CON-dataset_tag-dataset_id_tag_id` | Sí (`REL-Dataset-tags`) |
| `FK-dataset_tag.tag_id` | `dataset_tag` | `tag_id` | `tags` | CASCADE | No | `IDX-dataset_tag-tag_id` | Sí (`REL-Tag-datasets`) |
| `FK-information_requests.requester_id` | `information_requests` | `requester_id` | `users` | RESTRICT | No | `IDX-information_requests-requester_id_created_at` | No → `GAP-001` |
| `FK-information_requests.organization_id` | `information_requests` | `organization_id` | `organizations` | RESTRICT | No | `IDX-information_requests-organization_id_status` | No → `GAP-006` |
| `FK-information_request_documents.information_request_id` | `information_request_documents` | `information_request_id` | `information_requests` | CASCADE | No | `IDX-information_request_documents-information_request_id_received_at` | Sí (`REL-InformationRequest-documents`) |
| `FK-information_request_events.information_request_id` | `information_request_events` | `information_request_id` | `information_requests` | CASCADE | No | `IDX-information_request_events-information_request_id_occurred_at` | No → `GAP-007` |
| `FK-information_request_events.created_by_id` | `information_request_events` | `created_by_id` | `users` | RESTRICT | No | `IDX-information_request_events-created_by_id` | No → `GAP-001` |
| `FK-surveys.creator_id` | `surveys` | `creator_id` | `users` | RESTRICT | No | INDEX en columna (`GAP-035`) | Sí (`REL-User-surveys`) |
| `FK-surveys.zone_id` | `surveys` | `zone_id` | `zones` | NULL | Sí | `IDX-surveys-zone_id_status` | No → `GAP-003` |
| `FK-survey_questions.survey_id` | `survey_questions` | `survey_id` | `surveys` | CASCADE | No | `IDX-survey_questions-survey_id_position` | Sí (`REL-Survey-questions`) |
| `FK-survey_options.question_id` | `survey_options` | `question_id` | `survey_questions` | CASCADE | No | `IDX-survey_options-question_id_position` | Sí (`REL-SurveyQuestion-options`) |
| `FK-survey_submissions.survey_id` | `survey_submissions` | `survey_id` | `surveys` | CASCADE | No | `IDX-survey_submissions-survey_id_submitted_at` | Sí (`REL-Survey-submissions`) |
| `FK-survey_submissions.user_id` | `survey_submissions` | `user_id` | `users` | CASCADE | Sí | `IDX-survey_submissions-user_id` | Sí (`REL-User-survey_submissions`) |
| `FK-survey_answers.submission_id` | `survey_answers` | `submission_id` | `survey_submissions` | CASCADE | No | `CON-survey_answers-submission_id_question_id_option_id` | Sí (`REL-SurveySubmission-answers`) |
| `FK-survey_answers.question_id` | `survey_answers` | `question_id` | `survey_questions` | CASCADE | No | `IDX-survey_answers-question_id_option_id` | No → `GAP-010` |
| `FK-survey_answers.option_id` | `survey_answers` | `option_id` | `survey_options` | RESTRICT | Sí | Sin índice explícito | No → `GAP-010` |
| `FK-survey_answers.zone_id` | `survey_answers` | `zone_id` | `zones` | RESTRICT | Sí | `IDX-survey_answers-zone_id` | No → `GAP-003` |
| `FK-analyses.author_id` | `analyses` | `author_id` | `users` | RESTRICT | No | INDEX en columna (`GAP-035`) | Sí (`REL-User-analyses`) |
| `FK-analyses.zone_id` | `analyses` | `zone_id` | `zones` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-003` |
| `FK-analysis_claims.analysis_id` | `analysis_claims` | `analysis_id` | `analyses` | CASCADE | No | `IDX-analysis_claims-analysis_id_kind_status` | Sí (`REL-Analysis-claims`) |
| `FK-analysis_claims.author_id` | `analysis_claims` | `author_id` | `users` | RESTRICT | No | INDEX en columna (`GAP-035`) | No → `GAP-001` |
| `FK-analysis_visualizations.analysis_id` | `analysis_visualizations` | `analysis_id` | `analyses` | CASCADE | No | `IDX-analysis_visualizations-analysis_id_created_at` | Sí (`REL-Analysis-visualizations`) |
| `FK-analysis_comments.analysis_id` | `analysis_comments` | `analysis_id` | `analyses` | CASCADE | No | `IDX-analysis_comments-analysis_id_created_at` | Sí (`REL-Analysis-comments`) |
| `FK-analysis_comments.user_id` | `analysis_comments` | `user_id` | `users` | RESTRICT | No | INDEX en columna (`GAP-035`) | No → `GAP-001` |
| `FK-analysis_comments.parent_id` | `analysis_comments` | `parent_id` | `analysis_comments` | CASCADE | Sí | Sin índice explícito | No → `GAP-009` |
| `FK-reports.reporter_id` | `reports` | `reporter_id` | `users` | RESTRICT | No | `CON-reports-reporter_id_target_type_target_id` | Sí (`REL-User-reports`) |
| `FK-reports.resolved_by_id` | `reports` | `resolved_by_id` | `users` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-001` |
| `FK-moderation_actions.moderator_id` | `moderation_actions` | `moderator_id` | `users` | RESTRICT | No | `IDX-moderation_actions-moderator_id_created_at` | No → `GAP-001` |
| `FK-moderation_actions.report_id` | `moderation_actions` | `report_id` | `reports` | NULL | Sí | INDEX en columna (`GAP-035`) | No → `GAP-012` |
| `FK-analysis_dataset_versions.analysis_id` | `analysis_dataset_versions` | `analysis_id` | `analyses` | CASCADE | No | `CON-analysis_dataset_versions-analysis_id_dataset_version_id` | Sí (`REL-Analysis-dataset_versions`) |
| `FK-analysis_dataset_versions.dataset_version_id` | `analysis_dataset_versions` | `dataset_version_id` | `dataset_versions` | RESTRICT | No | `IDX-analysis_dataset_versions-dataset_version_id` | No → `GAP-008` |
| `FK-analysis_surveys.analysis_id` | `analysis_surveys` | `analysis_id` | `analyses` | CASCADE | No | `CON-analysis_surveys-analysis_id_survey_id` | Sí (`REL-Analysis-surveys`) |
| `FK-analysis_surveys.survey_id` | `analysis_surveys` | `survey_id` | `surveys` | CASCADE | No | `IDX-analysis_surveys-survey_id` | No → `GAP-008` |
| `FK-claim_source.claim_id` | `claim_source` | `claim_id` | `analysis_claims` | CASCADE | No | `CON-claim_source-claim_id_source_id` | Sí (`REL-AnalysisClaim-sources`) |
| `FK-claim_source.source_id` | `claim_source` | `source_id` | `sources` | RESTRICT | No | `IDX-claim_source-source_id` | No → `GAP-011` |
| `FK-claim_reviews.claim_id` | `claim_reviews` | `claim_id` | `analysis_claims` | CASCADE | No | `CON-claim_reviews-claim_id_user_id` | Sí (`REL-AnalysisClaim-reviews`) |
| `FK-claim_reviews.user_id` | `claim_reviews` | `user_id` | `users` | RESTRICT | No | `IDX-claim_reviews-user_id` | No → `GAP-001` |
| `FK-reputation_events.user_id` | `reputation_events` | `user_id` | `users` | RESTRICT | No | `IDX-reputation_events-user_id_created_at` | Sí (`REL-User-reputation_events`) |

## Conteo por política

| `ON DELETE` | FKs |
|---|---|
| RESTRICT | 24 |
| CASCADE | 30 |
| NULL (`SET NULL`) | 16 |

## Consultas frecuentes

- **Dependen de `users`** (22 FKs): ver filas con Padre `users`. Además `sessions.user_id` no es FK (`GAP-026`).
- **Dependen de `datasets`**: `FK-dataset_versions.dataset_id`, `FK-dataset_tag.dataset_id`.
- **Dependen de `dataset_versions`**: `FK-dataset_resources.dataset_version_id`, `FK-analysis_dataset_versions.dataset_version_id`, `FK-dataset_versions.previous_version_id`.
- **Dependen de `analyses`**: `FK-analysis_claims.analysis_id`, `FK-analysis_visualizations.analysis_id`, `FK-analysis_comments.analysis_id`, `FK-analysis_dataset_versions.analysis_id`, `FK-analysis_surveys.analysis_id`.
- **Dependen de `surveys`**: `FK-survey_questions.survey_id`, `FK-survey_submissions.survey_id`, `FK-analysis_surveys.survey_id`.
- **Dependen de `organizations`**: `FK-sources.organization_id`, `FK-datasets.organization_id`, `FK-information_requests.organization_id`, `FK-organizations.parent_id`.
- **Dependen de `zones`**: `FK-users.zone_id`, `FK-datasets.zone_id`, `FK-surveys.zone_id`, `FK-analyses.zone_id`, `FK-survey_answers.zone_id`, `FK-zones.parent_id`.
- **Dependen de `sources`**: `FK-article_source.source_id`, `FK-claim_source.source_id`.
- **Dependen de `reports`**: `FK-moderation_actions.report_id`.
- **Sobre soft delete**: 14 tablas padre no disparan `CASCADE`/`RESTRICT`/`NULL` al borrarse lógicamente (`GAP-030`).
