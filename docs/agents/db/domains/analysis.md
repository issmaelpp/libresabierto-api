---
id: DOM-analysis
type: domain
tables: [analyses, analysis_claims, analysis_visualizations, analysis_comments, analysis_dataset_versions, analysis_surveys, claim_source, claim_reviews]
status: derived
updated: 2026-12-18
---

# `DOM-analysis` — Análisis y verificación

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `analyses` | `ENT-analysis` | `Analysis` | `MIG-2026_12_15_000007` | `db/entities/analysis/analyses.md` |
| `analysis_claims` | `ENT-analysis_claim` | `AnalysisClaim` | `MIG-2026_12_15_000007` | `db/entities/analysis/analysis_claims.md` |
| `analysis_visualizations` | `ENT-analysis_visualization` | `AnalysisVisualization` | `MIG-2026_12_15_000007` | `db/entities/analysis/analysis_visualizations.md` |
| `analysis_comments` | `ENT-analysis_comment` | `AnalysisComment` | `MIG-2026_12_15_000007` | `db/entities/analysis/analysis_comments.md` |
| `analysis_dataset_versions` | `ENT-analysis_dataset_version` | `AnalysisDatasetVersion` | `MIG-2026_12_15_000009` | `db/entities/analysis/analysis_dataset_versions.md` |
| `analysis_surveys` | `ENT-analysis_survey` | `AnalysisSurvey` | `MIG-2026_12_15_000009` | `db/entities/analysis/analysis_surveys.md` |
| `claim_source` | `ENT-claim_source` | `ClaimSource` | `MIG-2026_12_15_000009` | `db/entities/analysis/claim_source.md` |
| `claim_reviews` | `ENT-claim_review` | `ClaimReview` | `MIG-2026_12_15_000009` | `db/entities/analysis/claim_reviews.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ ANALYSES : author_id
    ZONES |o--o{ ANALYSES : zone_id
    ANALYSES ||--o{ ANALYSIS_CLAIMS : analysis_id
    USERS ||--o{ ANALYSIS_CLAIMS : author_id
    ANALYSES ||--o{ ANALYSIS_VISUALIZATIONS : analysis_id
    ANALYSES ||--o{ ANALYSIS_COMMENTS : analysis_id
    USERS ||--o{ ANALYSIS_COMMENTS : user_id
    ANALYSES ||--o{ ANALYSIS_DATASET_VERSIONS : analysis_id
    DATASET_VERSIONS ||--o{ ANALYSIS_DATASET_VERSIONS : dataset_version_id
    ANALYSES ||--o{ ANALYSIS_SURVEYS : analysis_id
    SURVEYS ||--o{ ANALYSIS_SURVEYS : survey_id
    ANALYSIS_CLAIMS ||--o{ CLAIM_SOURCE : claim_id
    SOURCES ||--o{ CLAIM_SOURCE : source_id
    ANALYSIS_CLAIMS ||--o{ CLAIM_REVIEWS : claim_id
    USERS ||--o{ CLAIM_REVIEWS : user_id
```

## Flujo de verificación

1. `analyses` (contenedor) → `analysis_claims` (hipótesis/conclusión).
2. `claim_source` aporta evidencia (`supports`/`contradicts`/`context`) desde `sources`.
3. `claim_reviews` opina (`agree`/`disagree`/`needs_evidence`), una por usuario y claim.
4. `analysis_dataset_versions` y `analysis_surveys` fijan las fuentes de datos reproducibles.

## Puntos de atención

- `analyses`, `analysis_claims` y `analysis_comments` tienen soft delete; el resto no.
- `analysis_claims` tiene soft delete, sus `claim_source`/`claim_reviews` no.
- `dataset_version_id` en el pivote es RESTRICT; `survey_id` es CASCADE (políticas distintas entre pivotes hermanos).
- Relaciones `dataset_versions` y `surveys` se declaran como `HasMany` sobre el pivote (patrón B, ver `db/relations/pivots.md`).
- `claim_source` UNIQUE (`claim_id`, `source_id`) impide dos posturas de la misma fuente sobre el mismo claim.
- `analyses.status` incluye `open` (`GAP-025`).
- `DatasetVersion`/`Survey` no declaran inversas (`GAP-008`); `AnalysisComment` no declara `children` (`GAP-009`).
- `reports`/`moderation_actions` apuntan a `analysis`, `analysis_comment`, `analysis_claim` por `target_type` (`GAP-016`).
