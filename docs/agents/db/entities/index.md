---
id: DB-entities-index
type: index
status: declared
updated: 2026-12-23
---

# Índice de entidades

Una ficha por tabla. Ruta: `db/entities/<dominio>/<tabla>.md`.

## `identity`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `users` | `ENT-user` | `User` | Sí | [identity/users.md](identity/users.md) |
| `sessions` | `ENT-session` | — | No | [identity/sessions.md](identity/sessions.md) |
| `zones` | `ENT-zone` | `Zone` | Sí | [identity/zones.md](identity/zones.md) |
| `api_tokens` | `ENT-api_token` | `ApiToken` | No | [identity/api_tokens.md](identity/api_tokens.md) |

## `shared`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `organizations` | `ENT-organization` | `Organization` | Sí | [shared/organizations.md](shared/organizations.md) |
| `licenses` | `ENT-license` | `License` | No | [shared/licenses.md](shared/licenses.md) |
| `categories` | `ENT-category` | `Category` | Sí | [shared/categories.md](shared/categories.md) |
| `tags` | `ENT-tag` | `Tag` | No | [shared/tags.md](shared/tags.md) |
| `media` | `ENT-media` | `Media` | Sí | [shared/media.md](shared/media.md) |

## `journalism`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `articles` | `ENT-article` | `Article` | Sí | [journalism/articles.md](journalism/articles.md) |
| `article_revisions` | `ENT-article_revision` | `ArticleRevision` | No | [journalism/article_revisions.md](journalism/article_revisions.md) |
| `article_tag` | `ENT-article_tag` | — (pivote) | No | [journalism/article_tag.md](journalism/article_tag.md) |
| `article_comments` | `ENT-article_comment` | `ArticleComment` | Sí | [journalism/article_comments.md](journalism/article_comments.md) |
| `article_reactions` | `ENT-article_reaction` | `ArticleReaction` | No | [journalism/article_reactions.md](journalism/article_reactions.md) |

## `sources`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `sources` | `ENT-source` | `Source` | Sí | [sources/sources.md](sources/sources.md) |
| `article_source` | `ENT-article_source` | `ArticleSource` | No | [sources/article_source.md](sources/article_source.md) |

## `open-data`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `datasets` | `ENT-dataset` | `Dataset` | Sí | [open-data/datasets.md](open-data/datasets.md) |
| `dataset_versions` | `ENT-dataset_version` | `DatasetVersion` | No | [open-data/dataset_versions.md](open-data/dataset_versions.md) |
| `dataset_resources` | `ENT-dataset_resource` | `DatasetResource` | No | [open-data/dataset_resources.md](open-data/dataset_resources.md) |
| `dataset_tag` | `ENT-dataset_tag` | — (pivote) | No | [open-data/dataset_tag.md](open-data/dataset_tag.md) |

## `information-requests`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `information_requests` | `ENT-information_request` | `InformationRequest` | Sí | [information-requests/information_requests.md](information-requests/information_requests.md) |
| `information_request_documents` | `ENT-information_request_document` | `InformationRequestDocument` | No | [information-requests/information_request_documents.md](information-requests/information_request_documents.md) |
| `information_request_events` | `ENT-information_request_event` | `InformationRequestEvent` | No | [information-requests/information_request_events.md](information-requests/information_request_events.md) |

## `surveys`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `surveys` | `ENT-survey` | `Survey` | Sí | [surveys/surveys.md](surveys/surveys.md) |
| `survey_questions` | `ENT-survey_question` | `SurveyQuestion` | No | [surveys/survey_questions.md](surveys/survey_questions.md) |
| `survey_options` | `ENT-survey_option` | `SurveyOption` | No | [surveys/survey_options.md](surveys/survey_options.md) |
| `survey_submissions` | `ENT-survey_submission` | `SurveySubmission` | No | [surveys/survey_submissions.md](surveys/survey_submissions.md) |
| `survey_answers` | `ENT-survey_answer` | `SurveyAnswer` | No | [surveys/survey_answers.md](surveys/survey_answers.md) |

## `analysis`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `analyses` | `ENT-analysis` | `Analysis` | Sí | [analysis/analyses.md](analysis/analyses.md) |
| `analysis_claims` | `ENT-analysis_claim` | `AnalysisClaim` | Sí | [analysis/analysis_claims.md](analysis/analysis_claims.md) |
| `analysis_visualizations` | `ENT-analysis_visualization` | `AnalysisVisualization` | No | [analysis/analysis_visualizations.md](analysis/analysis_visualizations.md) |
| `analysis_comments` | `ENT-analysis_comment` | `AnalysisComment` | Sí | [analysis/analysis_comments.md](analysis/analysis_comments.md) |
| `analysis_dataset_versions` | `ENT-analysis_dataset_version` | `AnalysisDatasetVersion` | No | [analysis/analysis_dataset_versions.md](analysis/analysis_dataset_versions.md) |
| `analysis_surveys` | `ENT-analysis_survey` | `AnalysisSurvey` | No | [analysis/analysis_surveys.md](analysis/analysis_surveys.md) |
| `claim_source` | `ENT-claim_source` | `ClaimSource` | No | [analysis/claim_source.md](analysis/claim_source.md) |
| `claim_reviews` | `ENT-claim_review` | `ClaimReview` | No | [analysis/claim_reviews.md](analysis/claim_reviews.md) |

## `moderation`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `reports` | `ENT-report` | `Report` | No | [moderation/reports.md](moderation/reports.md) |
| `moderation_actions` | `ENT-moderation_action` | `ModerationAction` | No | [moderation/moderation_actions.md](moderation/moderation_actions.md) |

## `reputation`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `reputation_events` | `ENT-reputation_event` | `ReputationEvent` | No | [reputation/reputation_events.md](reputation/reputation_events.md) |

## `platform`
| Tabla | ENT | Modelo | Soft delete | Ficha |
|---|---|---|---|---|
| `cache` | `ENT-cache` | — | No | [platform/cache.md](platform/cache.md) |
| `cache_locks` | `ENT-cache_lock` | — | No | [platform/cache_locks.md](platform/cache_locks.md) |
| `jobs` | `ENT-job` | — | No | [platform/jobs.md](platform/jobs.md) |
| `failed_jobs` | `ENT-failed_job` | — | No | [platform/failed_jobs.md](platform/failed_jobs.md) |
| `job_batches` | `ENT-job_batch` | — | No | [platform/job_batches.md](platform/job_batches.md) |
| `job_batch_jobs` | `ENT-job_batch_job` | — | No | [platform/job_batch_jobs.md](platform/job_batch_jobs.md) |
