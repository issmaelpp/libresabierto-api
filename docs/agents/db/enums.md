---
id: DB-enums
type: reference
status: declared
updated: 2026-12-18
---

# Enumeraciones

28 enums. Todos son `declared` en las migraciones. La columna "Default" indica el valor por defecto declarado; `—` significa que la fuente no declara default (la columna es `NOT NULL`, ver `GAP-022` para el caso de `sources.kind`).

| ENM-ID | Tabla.columna | Valores | Default |
|---|---|---|---|
| `ENM-users_role` | `users.role` | `citizen`, `collaborator`, `editor`, `moderator`, `admin` | `citizen` |
| `ENM-zones_kind` | `zones.kind` | `city`, `neighborhood`, `rural_area`, `other` | `other` |
| `ENM-organizations_kind` | `organizations.kind` | `state`, `municipality`, `university`, `ngo`, `international`, `community`, `other` | `other` |
| `ENM-articles_kind` | `articles.kind` | `news`, `chronicle`, `opinion`, `fact_check`, `investigation` | `news` |
| `ENM-articles_status` | `articles.status` | `draft`, `in_review`, `published`, `archived` | `draft` |
| `ENM-article_reactions_kind` | `article_reactions.kind` | `useful`, `important` | — |
| `ENM-sources_kind` | `sources.kind` | `official`, `official_document`, `news_media`, `academic`, `citizen_record`, `dataset`, `other` | — |
| `ENM-datasets_status` | `datasets.status` | `draft`, `published`, `archived` | `draft` |
| `ENM-datasets_periodicity` | `datasets.periodicity` | `unknown`, `daily`, `weekly`, `monthly`, `quarterly`, `yearly`, `irregular`, `static` | `unknown` |
| `ENM-datasets_origin` | `datasets.origin` | `official_publication`, `information_request`, `community_collected`, `survey_derived`, `derived`, `other` | `other` |
| `ENM-dataset_resources_format` | `dataset_resources.format` | `csv`, `json`, `xlsx`, `pdf`, `geojson`, `xml`, `other` | `other` |
| `ENM-information_requests_status` | `information_requests.status` | `draft`, `submitted`, `acknowledged`, `partially_answered`, `answered`, `rejected`, `no_response`, `appealed`, `closed` | `draft` |
| `ENM-information_request_documents_kind` | `information_request_documents.kind` | `request`, `response`, `appeal`, `other` | `other` |
| `ENM-information_request_events_kind` | `information_request_events.kind` | `submitted`, `acknowledged`, `partially_answered`, `answered`, `rejected`, `appealed`, `closed`, `note` | — |
| `ENM-surveys_status` | `surveys.status` | `draft`, `open`, `closed`, `archived` | `draft` |
| `ENM-surveys_results_visibility` | `surveys.results_visibility` | `public`, `after_close`, `private` | `after_close` |
| `ENM-survey_questions_question_type` | `survey_questions.question_type` | `text`, `textarea`, `number`, `boolean`, `single_choice`, `multiple_choice`, `date`, `rating`, `zone` | — |
| `ENM-analyses_status` | `analyses.status` | `draft`, `open`, `published`, `archived` | `draft` |
| `ENM-analysis_claims_kind` | `analysis_claims.kind` | `hypothesis`, `conclusion` | — |
| `ENM-analysis_claims_status` | `analysis_claims.status` | `proposed`, `confirmed`, `disputed`, `rejected` | `proposed` |
| `ENM-reports_target_type` | `reports.target_type` | `article`, `article_comment`, `analysis`, `analysis_comment`, `analysis_claim`, `dataset`, `user` | — |
| `ENM-reports_reason` | `reports.reason` | `spam`, `misinformation`, `harassment`, `privacy`, `copyright`, `off_topic`, `other` | `other` |
| `ENM-reports_status` | `reports.status` | `pending`, `reviewing`, `resolved`, `dismissed` | `pending` |
| `ENM-moderation_actions_target_type` | `moderation_actions.target_type` | `article`, `article_comment`, `analysis`, `analysis_comment`, `analysis_claim`, `dataset`, `user` | — |
| `ENM-moderation_actions_action_type` | `moderation_actions.action_type` | `warn`, `hide`, `restore`, `suspend_user`, `unsuspend_user`, `dismiss_report` | — |
| `ENM-claim_source_stance` | `claim_source.stance` | `supports`, `contradicts`, `context` | — |
| `ENM-claim_reviews_verdict` | `claim_reviews.verdict` | `agree`, `disagree`, `needs_evidence` | — |
| `ENM-reputation_events_reason` | `reputation_events.reason` | `article_published`, `dataset_published`, `analysis_published`, `claim_confirmed`, `report_upheld`, `manual_adjustment`, `other` | — |

## Enums compartidos

`ENM-reports_target_type` y `ENM-moderation_actions_target_type` tienen exactamente los mismos 7 valores. Se documentan por separado porque son columnas distintas, pero cualquier cambio debe aplicarse a ambas.

## Estados por entidad

| Entidad | Enum de estado | Ciclo |
|---|---|---|
| `articles` | `ENM-articles_status` | `draft` → `in_review` → `published` → `archived` |
| `datasets` | `ENM-datasets_status` | `draft` → `published` → `archived` |
| `surveys` | `ENM-surveys_status` | `draft` → `open` → `closed` → `archived` |
| `analyses` | `ENM-analyses_status` | `draft` → `open` → `published` → `archived` |
| `analysis_claims` | `ENM-analysis_claims_status` | `proposed` → `confirmed` / `disputed` / `rejected` |
| `information_requests` | `ENM-information_requests_status` | `draft` → `submitted` → `acknowledged` → `partially_answered` / `answered` / `rejected` / `no_response` → `appealed` → `closed` |
| `reports` | `ENM-reports_status` | `pending` → `reviewing` → `resolved` / `dismissed` |

Las transiciones son `inferred`: la fuente solo enumera valores, no valida el orden. No las uses como regla de negocio sin verificar en código.
