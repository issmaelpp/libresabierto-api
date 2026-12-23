---
id: ENT-analysis
type: entity
domain: DOM-analysis
table: TBL-analyses
model: MDL-Analysis
migration: MIG-2026_12_15_000007
status: declared
sources:
  - database/migrations/2026_12_15_000007_create_analysis_tables.rs
  - src/models (Modelo Analysis)
verified_against_code: false
related: [ENT-user, ENT-zone, ENT-analysis_claim, ENT-analysis_visualization, ENT-analysis_comment, ENT-analysis_dataset_version, ENT-analysis_survey]
---

# ENT-analysis — `analyses`

**Resumen.** Análisis publicable con autor, zona, resumen, estado y cuerpo. Agrupa claims, visualizaciones, comentarios y vínculos a versiones de dataset y encuestas.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `analyses` (`TBL-analyses`) |
| Modelo | `Analysis` (`MDL-Analysis`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000007` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `author_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `zone_id` | foreign_id | Sí | — | FK → `zones.id` NULL ON DELETE; INDEX |
| `title` | string | No | — | |
| `slug` | string | No | — | UNIQUE parcial `CON-analyses_slug_active_unique` (`slug`) WHERE `deleted_at IS NULL` |
| `summary` | text | Sí | — | |
| `body` | long_text | Sí | — | |
| `status` | enum | No | `draft` | `ENM-analyses_status` |
| `published_at` | timestamp | Sí | — | |
| `hidden_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-analyses.author_id` | `author_id` | `TBL-users.id` | RESTRICT | INDEX en columna (`GAP-035`) | No |
| `FK-analyses.zone_id` | `zone_id` | `TBL-zones.id` | NULL | INDEX en columna (`GAP-035`) | Sí |

## Relaciones declaradas (`Analysis`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Analysis-author` | `author` | BelongsTo | `MDL-User` | `analyses.author_id` |
| `REL-Analysis-zone` | `zone` | BelongsTo, opcional | `MDL-Zone` | `analyses.zone_id` |
| `REL-Analysis-claims` | `claims` | HasMany | `MDL-AnalysisClaim` | `analysis_claims.analysis_id` |
| `REL-Analysis-visualizations` | `visualizations` | HasMany | `MDL-AnalysisVisualization` | `analysis_visualizations.analysis_id` |
| `REL-Analysis-comments` | `comments` | HasMany | `MDL-AnalysisComment` | `analysis_comments.analysis_id` |
| `REL-Analysis-dataset_versions` | `dataset_versions` | HasMany | `MDL-AnalysisDatasetVersion` | `analysis_dataset_versions.analysis_id` |
| `REL-Analysis-surveys` | `surveys` | HasMany | `MDL-AnalysisSurvey` | `analysis_surveys.analysis_id` |

Nota: `dataset_versions` y `surveys` son `HasMany` sobre los modelos pivote, no `BelongsToMany` directos (`GAP-023` como patrón análogo; ver `db/relations/pivots.md`).

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-analysis_claim` | `FK-analysis_claims.analysis_id` | CASCADE | Sí (`REL-Analysis-claims`) |
| `ENT-analysis_visualization` | `FK-analysis_visualizations.analysis_id` | CASCADE | Sí (`REL-Analysis-visualizations`) |
| `ENT-analysis_comment` | `FK-analysis_comments.analysis_id` | CASCADE | Sí (`REL-Analysis-comments`) |
| `ENT-analysis_dataset_version` | `FK-analysis_dataset_versions.analysis_id` | CASCADE | Sí (`REL-Analysis-dataset_versions`) |
| `ENT-analysis_survey` | `FK-analysis_surveys.analysis_id` | CASCADE | Sí (`REL-Analysis-surveys`) |

Además, `reports` y `moderation_actions` pueden apuntar a un análisis mediante `target_type = 'analysis'` + `target_id` (`GAP-016`).

## Restricciones e índices

- `CON-analyses_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`
- `IDX-analyses-status_published_at` — (`status`, `published_at`)
- INDEX de columna en `author_id` y `zone_id` (`GAP-035`)

## Enumeraciones

- `ENM-analyses_status`: `draft`, `open`, `published`, `archived` (default `draft`)

## Vacíos y notas

- `GAP-003` — `Zone` no declara `analyses`.
- `GAP-025` — `analyses.status` incluye `open`, valor atípico para un análisis frente a `articles`/`datasets`.
- `GAP-030` — los hijos son `CASCADE` pero `analyses` usa soft delete: no se disparan.
- `[inferred]` `Comparison` entre `published_at`, `hidden_at` y `status` es responsabilidad de la aplicación.
