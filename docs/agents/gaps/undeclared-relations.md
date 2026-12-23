---
id: GAPS-undeclared-relations
type: reference
status: derived
updated: 2026-12-23
---

# Relaciones no declaradas (`GAP-001` … `GAP-015`)

FKs que existen en el esquema pero cuyo modelo padre **no** declara una relación inversa en la documentación de origen. Un agente que navegue solo por el modelo no las encontrará.

Todas son `derived` (cruce del esquema de tablas y de las relaciones declaradas por los modelos). Verificar en `src/models/` antes de asumir que realmente no existen.

## `GAP-001` — `User`: 15 inversas faltantes

`User` declara 8 relaciones (`zone`, `articles`, `datasets`, `surveys`, `survey_submissions`, `analyses`, `reputation_events`, `reports`). Faltan:

| FK | Relación esperable |
|---|---|
| `media.uploader_id` | `media` |
| `articles.editor_id` | `edited_articles` (editor) |
| `article_revisions.editor_id` | `article_revisions` |
| `article_comments.user_id` | `article_comments` |
| `article_reactions.user_id` | `article_reactions` |
| `sources.created_by_id` | `sources` |
| `dataset_versions.created_by_id` | `dataset_versions` |
| `information_requests.requester_id` | `information_requests` |
| `information_request_events.created_by_id` | `information_request_events` |
| `analysis_claims.author_id` | `analysis_claims` |
| `analysis_comments.user_id` | `analysis_comments` |
| `reports.resolved_by_id` | `resolved_reports` |
| `moderation_actions.moderator_id` | `moderation_actions` |
| `claim_reviews.user_id` | `claim_reviews` |
| `api_tokens.user_id` | `api_tokens` |

Nota: los nombres de relación esperables son propuesta, no dato de la fuente.

## `GAP-002` — `Category.datasets`

FK `FK-datasets.category_id` → `categories.id` (NULL ON DELETE). `Category` solo declara `articles`.

## `GAP-003` — `Zone`: 4 inversas faltantes

FKs `datasets.zone_id`, `surveys.zone_id`, `analyses.zone_id`, `survey_answers.zone_id`. `Zone` declara solo `users`, `parent`, `children`.

## `GAP-004` — `Media.articles`

FK `articles.cover_media_id` → `media.id`. `Media` solo declara `uploader`.

## `GAP-005` — `Article.reactions`

FK `article_reactions.article_id` → `articles.id`. `Article` declara `revisions`, `comments`, `tags`, `sources`, pero no `reactions`.

## `GAP-006` — `Organization`: 3 inversas faltantes

FKs `sources.organization_id`, `information_requests.organization_id` y `organizations.parent_id` (falta `children`). `Organization` declara solo `datasets` y `parent`.

## `GAP-007` — `InformationRequest`: 2 inversas faltantes

FKs `information_request_events.information_request_id` y `datasets.information_request_id`. `InformationRequest` declara `requester`, `organization`, `documents`; faltan `events` y `datasets`.

## `GAP-008` — Análisis desde datasets y encuestas

- `analysis_dataset_versions.dataset_version_id` → `dataset_versions.id`: `DatasetVersion` no declara `analyses` (y `Dataset` tampoco).
- `analysis_surveys.survey_id` → `surveys.id`: `Survey` no declara `analyses`.

Sí existe la dirección `Analysis.dataset_versions` / `Analysis.surveys`.

## `GAP-009` — Hijos de comentarios

`article_comments.parent_id` y `analysis_comments.parent_id` son autorreferencias. Ambos modelos declaran `parent`, ninguno declara `children`.

## `GAP-010` — Respuestas de preguntas/opciones

`survey_answers.question_id` → `survey_questions.id` y `survey_answers.option_id` → `survey_options.id`. `SurveyQuestion` y `SurveyOption` no declaran `answers`.

## `GAP-011` — `Source.claim_sources`

FK `claim_source.source_id` → `sources.id`. `Source` declara `article_sources` pero no `claim_sources`.

## `GAP-012` — `Report.actions`

FK `moderation_actions.report_id` → `reports.id`. `Report` declara solo `reporter` y `resolved_by`; no declara `actions`.

## `GAP-013` — `Tag` sin unicidad ni soft delete

`tags.slug` no tiene UNIQUE (el resto de entidades con slug sí lo tiene). `tags` no tiene `deleted_at`, mientras `articles`/`datasets` sí. Consecuencia: no se puede reutilizar nombre/slug de forma controlada y el borrado es físico.

## `GAP-014` — `InformationRequestDocument` sin autor ni soft delete

La tabla no tiene `created_by_id` (no se sabe quién cargó el documento) ni `deleted_at`. `information_request_events` y `information_request_documents` difieren en columnas de auditoría.

## `GAP-015` — Pivotes sin modelo

`article_tag` y `dataset_tag` no tienen modelo documentado. Funcionan con `BelongsToMany` de `Article`/`Dataset` ↔ `Tag`. No hay acceso directo tipado sin crear un modelo o consulta manual.
