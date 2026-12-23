---
id: DB-relations-matrix
type: reference
status: declared
updated: 2026-12-23
---

# Matriz de relaciones declaradas

100 relaciones declaradas por los modelos. `opcional` reproduce el flag de la fuente; `—` significa que la relación no declara opcionalidad o no aplica.
El FK/pivote indicado es el que vincula; cuando la fuente no lo declara explícitamente, se deriva del esquema (`derived`).

| REL-ID | Modelo | Relación | Tipo | Destino | FK / pivote |
|---|---|---|---|---|---|
| `REL-Analysis-author` | `Analysis` | `author` | BelongsTo | `User` | `analyses.author_id` |
| `REL-Analysis-zone` | `Analysis` | `zone` | BelongsTo (opcional) | `Zone` | `analyses.zone_id` |
| `REL-Analysis-claims` | `Analysis` | `claims` | HasMany | `AnalysisClaim` | `analysis_claims.analysis_id` |
| `REL-Analysis-visualizations` | `Analysis` | `visualizations` | HasMany | `AnalysisVisualization` | `analysis_visualizations.analysis_id` |
| `REL-Analysis-comments` | `Analysis` | `comments` | HasMany | `AnalysisComment` | `analysis_comments.analysis_id` |
| `REL-Analysis-dataset_versions` | `Analysis` | `dataset_versions` | HasMany | `AnalysisDatasetVersion` | `analysis_dataset_versions.analysis_id` |
| `REL-Analysis-surveys` | `Analysis` | `surveys` | HasMany | `AnalysisSurvey` | `analysis_surveys.analysis_id` |
| `REL-AnalysisClaim-analysis` | `AnalysisClaim` | `analysis` | BelongsTo | `Analysis` | `analysis_claims.analysis_id` |
| `REL-AnalysisClaim-author` | `AnalysisClaim` | `author` | BelongsTo | `User` | `analysis_claims.author_id` |
| `REL-AnalysisClaim-sources` | `AnalysisClaim` | `sources` | HasMany | `ClaimSource` | `foreign_key = claim_id` (`claim_source.claim_id`) |
| `REL-AnalysisClaim-reviews` | `AnalysisClaim` | `reviews` | HasMany | `ClaimReview` | `foreign_key = claim_id` (`claim_reviews.claim_id`) |
| `REL-AnalysisComment-analysis` | `AnalysisComment` | `analysis` | BelongsTo | `Analysis` | `analysis_comments.analysis_id` |
| `REL-AnalysisComment-user` | `AnalysisComment` | `user` | BelongsTo | `User` | `analysis_comments.user_id` |
| `REL-AnalysisComment-parent` | `AnalysisComment` | `parent` | BelongsTo (opcional) | `AnalysisComment` | `analysis_comments.parent_id` |
| `REL-AnalysisDatasetVersion-analysis` | `AnalysisDatasetVersion` | `analysis` | BelongsTo | `Analysis` | `analysis_dataset_versions.analysis_id` |
| `REL-AnalysisDatasetVersion-dataset_version` | `AnalysisDatasetVersion` | `dataset_version` | BelongsTo | `DatasetVersion` | `analysis_dataset_versions.dataset_version_id` |
| `REL-AnalysisSurvey-analysis` | `AnalysisSurvey` | `analysis` | BelongsTo | `Analysis` | `analysis_surveys.analysis_id` |
| `REL-AnalysisSurvey-survey` | `AnalysisSurvey` | `survey` | BelongsTo | `Survey` | `analysis_surveys.survey_id` |
| `REL-AnalysisVisualization-analysis` | `AnalysisVisualization` | `analysis` | BelongsTo | `Analysis` | `analysis_visualizations.analysis_id` |
| `REL-Article-author` | `Article` | `author` | BelongsTo | `User` | `articles.author_id` |
| `REL-Article-editor` | `Article` | `editor` | BelongsTo (opcional) | `User` | `articles.editor_id` |
| `REL-Article-category` | `Article` | `category` | BelongsTo (opcional) | `Category` | `articles.category_id` |
| `REL-Article-cover_media` | `Article` | `cover_media` | BelongsTo (opcional) | `Media` | `articles.cover_media_id` |
| `REL-Article-revisions` | `Article` | `revisions` | HasMany | `ArticleRevision` | `article_revisions.article_id` |
| `REL-Article-comments` | `Article` | `comments` | HasMany | `ArticleComment` | `article_comments.article_id` |
| `REL-Article-tags` | `Article` | `tags` | BelongsToMany | `Tag` | pivote `article_tag` |
| `REL-Article-sources` | `Article` | `sources` | HasMany | `ArticleSource` | `article_source.article_id` |
| `REL-ArticleComment-article` | `ArticleComment` | `article` | BelongsTo | `Article` | `article_comments.article_id` |
| `REL-ArticleComment-user` | `ArticleComment` | `user` | BelongsTo | `User` | `article_comments.user_id` |
| `REL-ArticleComment-parent` | `ArticleComment` | `parent` | BelongsTo (opcional) | `ArticleComment` | `article_comments.parent_id` |
| `REL-ArticleReaction-article` | `ArticleReaction` | `article` | BelongsTo | `Article` | `article_reactions.article_id` |
| `REL-ArticleReaction-user` | `ArticleReaction` | `user` | BelongsTo | `User` | `article_reactions.user_id` |
| `REL-ArticleRevision-article` | `ArticleRevision` | `article` | BelongsTo | `Article` | `article_revisions.article_id` |
| `REL-ArticleRevision-editor` | `ArticleRevision` | `editor` | BelongsTo | `User` | `article_revisions.editor_id` |
| `REL-ArticleSource-article` | `ArticleSource` | `article` | BelongsTo | `Article` | `article_source.article_id` |
| `REL-ArticleSource-source` | `ArticleSource` | `source` | BelongsTo | `Source` | `article_source.source_id` |
| `REL-Category-articles` | `Category` | `articles` | HasMany | `Article` | `articles.category_id` |
| `REL-ClaimReview-claim` | `ClaimReview` | `claim` | BelongsTo | `AnalysisClaim` | `claim_reviews.claim_id` |
| `REL-ClaimReview-user` | `ClaimReview` | `user` | BelongsTo | `User` | `claim_reviews.user_id` |
| `REL-ClaimSource-claim` | `ClaimSource` | `claim` | BelongsTo | `AnalysisClaim` | `claim_source.claim_id` |
| `REL-ClaimSource-source` | `ClaimSource` | `source` | BelongsTo | `Source` | `claim_source.source_id` |
| `REL-Dataset-owner` | `Dataset` | `owner` | BelongsTo | `User` | `datasets.owner_id` |
| `REL-Dataset-organization` | `Dataset` | `organization` | BelongsTo (opcional) | `Organization` | `datasets.organization_id` |
| `REL-Dataset-license` | `Dataset` | `license` | BelongsTo (opcional) | `License` | `datasets.license_id` |
| `REL-Dataset-zone` | `Dataset` | `zone` | BelongsTo (opcional) | `Zone` | `datasets.zone_id` |
| `REL-Dataset-category` | `Dataset` | `category` | BelongsTo (opcional) | `Category` | `datasets.category_id` |
| `REL-Dataset-information_request` | `Dataset` | `information_request` | BelongsTo (opcional) | `InformationRequest` | `datasets.information_request_id` |
| `REL-Dataset-versions` | `Dataset` | `versions` | HasMany | `DatasetVersion` | `dataset_versions.dataset_id` |
| `REL-Dataset-tags` | `Dataset` | `tags` | BelongsToMany | `Tag` | pivote `dataset_tag` |
| `REL-DatasetResource-dataset_version` | `DatasetResource` | `dataset_version` | BelongsTo | `DatasetVersion` | `dataset_resources.dataset_version_id` |
| `REL-DatasetVersion-dataset` | `DatasetVersion` | `dataset` | BelongsTo | `Dataset` | `dataset_versions.dataset_id` |
| `REL-DatasetVersion-created_by` | `DatasetVersion` | `created_by` | BelongsTo | `User` | `dataset_versions.created_by_id` |
| `REL-DatasetVersion-previous_version` | `DatasetVersion` | `previous_version` | BelongsTo (opcional) | `DatasetVersion` | `dataset_versions.previous_version_id` |
| `REL-DatasetVersion-next_versions` | `DatasetVersion` | `next_versions` | HasMany | `DatasetVersion` | `foreign_key = previous_version_id` |
| `REL-DatasetVersion-resources` | `DatasetVersion` | `resources` | HasMany | `DatasetResource` | `dataset_resources.dataset_version_id` |
| `REL-InformationRequest-requester` | `InformationRequest` | `requester` | BelongsTo | `User` | `information_requests.requester_id` |
| `REL-InformationRequest-organization` | `InformationRequest` | `organization` | BelongsTo | `Organization` | `information_requests.organization_id` |
| `REL-InformationRequest-documents` | `InformationRequest` | `documents` | HasMany | `InformationRequestDocument` | `information_request_documents.information_request_id` |
| `REL-InformationRequestDocument-information_request` | `InformationRequestDocument` | `information_request` | BelongsTo | `InformationRequest` | `information_request_documents.information_request_id` |
| `REL-InformationRequestEvent-information_request` | `InformationRequestEvent` | `information_request` | BelongsTo | `InformationRequest` | `information_request_events.information_request_id` |
| `REL-InformationRequestEvent-created_by` | `InformationRequestEvent` | `created_by` | BelongsTo | `User` | `information_request_events.created_by_id` |
| `REL-License-datasets` | `License` | `datasets` | HasMany | `Dataset` | `datasets.license_id` |
| `REL-Media-uploader` | `Media` | `uploader` | BelongsTo | `User` | `media.uploader_id` |
| `REL-ModerationAction-moderator` | `ModerationAction` | `moderator` | BelongsTo | `User` | `moderation_actions.moderator_id` |
| `REL-ModerationAction-report` | `ModerationAction` | `report` | BelongsTo (opcional) | `Report` | `moderation_actions.report_id` |
| `REL-Organization-datasets` | `Organization` | `datasets` | HasMany | `Dataset` | `datasets.organization_id` |
| `REL-Organization-parent` | `Organization` | `parent` | BelongsTo (opcional) | `Organization` | `organizations.parent_id` |
| `REL-Report-reporter` | `Report` | `reporter` | BelongsTo | `User` | `reports.reporter_id` |
| `REL-Report-resolved_by` | `Report` | `resolved_by` | BelongsTo (opcional) | `User` | `reports.resolved_by_id` |
| `REL-ReputationEvent-user` | `ReputationEvent` | `user` | BelongsTo | `User` | `reputation_events.user_id` |
| `REL-Source-created_by` | `Source` | `created_by` | BelongsTo | `User` | `sources.created_by_id` |
| `REL-Source-organization` | `Source` | `organization` | BelongsTo (opcional) | `Organization` | `sources.organization_id` |
| `REL-Source-article_sources` | `Source` | `article_sources` | HasMany | `ArticleSource` | `article_source.source_id` |
| `REL-Survey-creator` | `Survey` | `creator` | BelongsTo | `User` | `surveys.creator_id` |
| `REL-Survey-zone` | `Survey` | `zone` | BelongsTo (opcional) | `Zone` | `surveys.zone_id` |
| `REL-Survey-questions` | `Survey` | `questions` | HasMany | `SurveyQuestion` | `survey_questions.survey_id` |
| `REL-Survey-submissions` | `Survey` | `submissions` | HasMany | `SurveySubmission` | `survey_submissions.survey_id` |
| `REL-SurveyAnswer-submission` | `SurveyAnswer` | `submission` | BelongsTo | `SurveySubmission` | `survey_answers.submission_id` |
| `REL-SurveyAnswer-question` | `SurveyAnswer` | `question` | BelongsTo | `SurveyQuestion` | `survey_answers.question_id` |
| `REL-SurveyAnswer-option` | `SurveyAnswer` | `option` | BelongsTo (opcional) | `SurveyOption` | `survey_answers.option_id` |
| `REL-SurveyAnswer-zone` | `SurveyAnswer` | `zone` | BelongsTo (opcional) | `Zone` | `survey_answers.zone_id` |
| `REL-SurveyOption-question` | `SurveyOption` | `question` | BelongsTo | `SurveyQuestion` | `survey_options.question_id` |
| `REL-SurveyQuestion-survey` | `SurveyQuestion` | `survey` | BelongsTo | `Survey` | `survey_questions.survey_id` |
| `REL-SurveyQuestion-options` | `SurveyQuestion` | `options` | HasMany | `SurveyOption` | `foreign_key = question_id` (`survey_options.question_id`) |
| `REL-SurveySubmission-survey` | `SurveySubmission` | `survey` | BelongsTo | `Survey` | `survey_submissions.survey_id` |
| `REL-SurveySubmission-user` | `SurveySubmission` | `user` | BelongsTo (opcional) | `User` | `survey_submissions.user_id` |
| `REL-SurveySubmission-answers` | `SurveySubmission` | `answers` | HasMany | `SurveyAnswer` | `foreign_key = submission_id` (`survey_answers.submission_id`) |
| `REL-Tag-articles` | `Tag` | `articles` | BelongsToMany | `Article` | pivote `article_tag` |
| `REL-Tag-datasets` | `Tag` | `datasets` | BelongsToMany | `Dataset` | pivote `dataset_tag` |
| `REL-User-zone` | `User` | `zone` | BelongsTo (opcional) | `Zone` | `users.zone_id` |
| `REL-User-articles` | `User` | `articles` | HasMany | `Article` | `foreign_key = author_id` |
| `REL-User-datasets` | `User` | `datasets` | HasMany | `Dataset` | `foreign_key = owner_id` |
| `REL-User-surveys` | `User` | `surveys` | HasMany | `Survey` | `foreign_key = creator_id` |
| `REL-User-survey_submissions` | `User` | `survey_submissions` | HasMany | `SurveySubmission` | `survey_submissions.user_id` |
| `REL-User-analyses` | `User` | `analyses` | HasMany | `Analysis` | `foreign_key = author_id` |
| `REL-User-reputation_events` | `User` | `reputation_events` | HasMany | `ReputationEvent` | `reputation_events.user_id` |
| `REL-User-reports` | `User` | `reports` | HasMany | `Report` | `foreign_key = reporter_id` |
| `REL-Zone-users` | `Zone` | `users` | HasMany | `User` | `users.zone_id` |
| `REL-Zone-parent` | `Zone` | `parent` | BelongsTo (opcional) | `Zone` | `zones.parent_id` |
| `REL-Zone-children` | `Zone` | `children` | HasMany | `Zone` | `foreign_key = parent_id` |

## Conteo por modelo

`Analysis` 7 · `AnalysisClaim` 4 · `AnalysisComment` 3 · `AnalysisDatasetVersion` 2 · `AnalysisSurvey` 2 · `AnalysisVisualization` 1 · `Article` 8 · `ArticleComment` 3 · `ArticleReaction` 2 · `ArticleRevision` 2 · `ArticleSource` 2 · `Category` 1 · `ClaimReview` 2 · `ClaimSource` 2 · `Dataset` 8 · `DatasetResource` 1 · `DatasetVersion` 5 · `InformationRequest` 3 · `InformationRequestDocument` 1 · `InformationRequestEvent` 2 · `License` 1 · `Media` 1 · `ModerationAction` 2 · `Organization` 2 · `Report` 2 · `ReputationEvent` 1 · `Source` 3 · `Survey` 4 · `SurveyAnswer` 4 · `SurveyOption` 1 · `SurveyQuestion` 2 · `SurveySubmission` 3 · `Tag` 2 · `User` 8 · `Zone` 3 = **100**.
