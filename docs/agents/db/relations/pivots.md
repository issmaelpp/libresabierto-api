---
id: DB-relations-pivots
type: reference
status: derived
updated: 2026-12-18
---

# Tablas pivote y patrones N:M

7 tablas intermedias. Dos patrones conviven y determinan cómo se consulta:

| Patrón | Cuándo | Tablas | Acceso |
|---|---|---|---|
| A — `BelongsToMany` sin modelo | Pivote sin atributos de negocio | `article_tag`, `dataset_tag` | `Article.tags` / `Tag.articles` / `Dataset.tags` / `Tag.datasets` |
| B — modelo pivote con `HasMany` | El vínculo tiene atributos propios | `article_source`, `analysis_dataset_versions`, `analysis_surveys`, `claim_source`, `claim_reviews` | `Article.sources` → `ArticleSource.source`; `Analysis.dataset_versions` → `AnalysisDatasetVersion.dataset_version` |

`GAP-023`: la fuente no explica por qué se eligió cada patrón. No asumas que se pueden usar `BelongsToMany` en el patrón B.

## Detalle por pivote

### `article_tag` (patrón A) — `ENT-article_tag`
- Columnas: `id`, `article_id` (CASCADE), `tag_id` (CASCADE), `created_at`, `updated_at`.
- Restricción: UNIQUE (`article_id`, `tag_id`); índice `tag_id`.
- Modelo: ninguno (`GAP-015`).

### `dataset_tag` (patrón A) — `ENT-dataset_tag`
- Columnas: `id`, `dataset_id` (CASCADE), `tag_id` (CASCADE), `created_at`, `updated_at`.
- Restricción: UNIQUE (`dataset_id`, `tag_id`); índice `tag_id`.
- Modelo: ninguno (`GAP-015`).

### `article_source` (patrón B) — `ENT-article_source`
- Modelo: `ArticleSource`.
- Columnas propias: `note` (text, nullable).
- FK: `article_id` CASCADE, `source_id` CASCADE. UNIQUE (`article_id`, `source_id`).
- Acceso: `Article.sources` (`HasMany ArticleSource`), `Source.article_sources`, `ArticleSource.article`, `ArticleSource.source`.

### `analysis_dataset_versions` (patrón B) — `ENT-analysis_dataset_version`
- Modelo: `AnalysisDatasetVersion`.
- Sin atributos propios (solo timestamps).
- FK: `analysis_id` CASCADE, `dataset_version_id` RESTRICT. UNIQUE (`analysis_id`, `dataset_version_id`).
- Acceso: `Analysis.dataset_versions` (`HasMany AnalysisDatasetVersion`), `AnalysisDatasetVersion.analysis`, `AnalysisDatasetVersion.dataset_version`.

### `analysis_surveys` (patrón B) — `ENT-analysis_survey`
- Modelo: `AnalysisSurvey`.
- Sin atributos propios.
- FK: `analysis_id` CASCADE, `survey_id` CASCADE. UNIQUE (`analysis_id`, `survey_id`).
- Acceso: `Analysis.surveys` (`HasMany AnalysisSurvey`), `AnalysisSurvey.analysis`, `AnalysisSurvey.survey`.

### `claim_source` (patrón B, con atributos) — `ENT-claim_source`
- Modelo: `ClaimSource`.
- Columnas propias: `stance` (`ENM-claim_source_stance`: `supports`, `contradicts`, `context`), `excerpt` (text, nullable).
- FK: `claim_id` CASCADE, `source_id` RESTRICT. UNIQUE (`claim_id`, `source_id`).
- Acceso: `AnalysisClaim.sources` (`HasMany ClaimSource`, `foreign_key = claim_id`), `ClaimSource.claim`, `ClaimSource.source`.

### `claim_reviews` (patrón B, con atributos) — `ENT-claim_review`
- Modelo: `ClaimReview`.
- Columnas propias: `verdict` (`ENM-claim_reviews_verdict`: `agree`, `disagree`, `needs_evidence`), `comment` (text, nullable).
- FK: `claim_id` CASCADE, `user_id` RESTRICT. UNIQUE (`claim_id`, `user_id`).
- Acceso: `AnalysisClaim.reviews` (`HasMany ClaimReview`, `foreign_key = claim_id`), `ClaimReview.claim`, `ClaimReview.user`.

## Recetas

| Objetivo | consulta |
|---|---|
| Etiquetas de un artículo | `article_tag` por `article_id` → `tags` (o `Article.tags`) |
| Fuentes de un artículo | `Article.sources` → `ArticleSource.source` (no `BelongsToMany`) |
| Versiones de dataset usadas por un análisis | `Analysis.dataset_versions` → `AnalysisDatasetVersion.dataset_version` |
| Encuestas de un análisis | `Analysis.surveys` → `AnalysisSurvey.survey` |
| Evidencia de un claim | `AnalysisClaim.sources` → `ClaimSource.excerpt`/`stance` |
| Votos de un claim | `AnalysisClaim.reviews` → `ClaimReview.verdict` |
