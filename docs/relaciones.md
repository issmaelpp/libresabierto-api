# Relaciones entre modelos

## Analysis
- author → User (BelongsTo)
- zone → Zone (BelongsTo, opcional)
- claims → AnalysisClaim (HasMany)
- visualizations → AnalysisVisualization (HasMany)
- comments → AnalysisComment (HasMany)
- dataset_versions → AnalysisDatasetVersion (HasMany)
- surveys → AnalysisSurvey (HasMany)

## AnalysisClaim
- analysis → Analysis (BelongsTo)
- author → User (BelongsTo)
- sources → ClaimSource (HasMany, foreign_key = "claim_id")
- reviews → ClaimReview (HasMany, foreign_key = "claim_id")

## AnalysisComment
- analysis → Analysis (BelongsTo)
- user → User (BelongsTo)
- parent → AnalysisComment (BelongsTo, opcional)

## AnalysisDatasetVersion
- analysis → Analysis (BelongsTo)
- dataset_version → DatasetVersion (BelongsTo)

## AnalysisSurvey
- analysis → Analysis (BelongsTo)
- survey → Survey (BelongsTo)

## AnalysisVisualization
- analysis → Analysis (BelongsTo)

## Article
- author → User (BelongsTo)
- editor → User (BelongsTo, opcional)
- category → Category (BelongsTo, opcional)
- cover_media → Media (BelongsTo, opcional)
- revisions → ArticleRevision (HasMany)
- comments → ArticleComment (HasMany)
- tags → Tag (BelongsToMany)
- sources → ArticleSource (HasMany)

## ArticleComment
- article → Article (BelongsTo)
- user → User (BelongsTo)
- parent → ArticleComment (BelongsTo, opcional)

## ArticleReaction
- article → Article (BelongsTo)
- user → User (BelongsTo)

## ArticleRevision
- article → Article (BelongsTo)
- editor → User (BelongsTo)

## ArticleSource
- article → Article (BelongsTo)
- source → Source (BelongsTo)

## Category
- articles → Article (HasMany)

## ClaimReview
- claim → AnalysisClaim (BelongsTo)
- user → User (BelongsTo)

## ClaimSource
- claim → AnalysisClaim (BelongsTo)
- source → Source (BelongsTo)

## Dataset
- owner → User (BelongsTo)
- organization → Organization (BelongsTo, opcional)
- license → License (BelongsTo, opcional)
- zone → Zone (BelongsTo, opcional)
- category → Category (BelongsTo, opcional)
- information_request → InformationRequest (BelongsTo, opcional)
- versions → DatasetVersion (HasMany)
- tags → Tag (BelongsToMany)

## DatasetResource
- dataset_version → DatasetVersion (BelongsTo)

## DatasetVersion
- dataset → Dataset (BelongsTo)
- created_by → User (BelongsTo)
- resources → DatasetResource (HasMany)

## InformationRequest
- requester → User (BelongsTo)
- organization → Organization (BelongsTo)
- documents → InformationRequestDocument (HasMany)

## InformationRequestDocument
- information_request → InformationRequest (BelongsTo)

## InformationRequestEvent
- information_request → InformationRequest (BelongsTo)
- created_by → User (BelongsTo)

## License
- datasets → Dataset (HasMany)

## Media
- uploader → User (BelongsTo)

## ModerationAction
- moderator → User (BelongsTo)
- report → Report (BelongsTo, opcional)

## Organization
- datasets → Dataset (HasMany)
- parent → Organization (BelongsTo, opcional)

## Report
- reporter → User (BelongsTo)
- resolved_by → User (BelongsTo, opcional)

## ReputationEvent
- user → User (BelongsTo)

## Source
- created_by → User (BelongsTo)
- organization → Organization (BelongsTo, opcional)
- article_sources → ArticleSource (HasMany)

## Survey
- creator → User (BelongsTo)
- zone → Zone (BelongsTo, opcional)
- questions → SurveyQuestion (HasMany)
- submissions → SurveySubmission (HasMany)

## SurveyAnswer
- submission → SurveySubmission (BelongsTo)
- question → SurveyQuestion (BelongsTo)
- option → SurveyOption (BelongsTo, opcional)
- zone → Zone (BelongsTo, opcional)

## SurveyOption
- question → SurveyQuestion (BelongsTo)

## SurveyQuestion
- survey → Survey (BelongsTo)
- options → SurveyOption (HasMany, foreign_key = "question_id")

## SurveySubmission
- survey → Survey (BelongsTo)
- user → User (BelongsTo, opcional)
- answers → SurveyAnswer (HasMany, foreign_key = "submission_id")

## Tag
- articles → Article (BelongsToMany)
- datasets → Dataset (BelongsToMany)

## User
- zone → Zone (BelongsTo, opcional)
- articles → Article (HasMany, foreign_key = "author_id")
- datasets → Dataset (HasMany, foreign_key = "owner_id")
- surveys → Survey (HasMany, foreign_key = "creator_id")
- survey_submissions → SurveySubmission (HasMany)
- analyses → Analysis (HasMany, foreign_key = "author_id")
- reputation_events → ReputationEvent (HasMany)
- reports → Report (HasMany, foreign_key = "reporter_id")

## Zone
- users → User (HasMany)
- parent → Zone (BelongsTo, opcional)
- children → Zone (HasMany, foreign_key = "parent_id")
