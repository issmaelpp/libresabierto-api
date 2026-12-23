---
id: ENT-analysis_survey
type: pivot
domain: DOM-analysis
table: TBL-analysis_surveys
model: MDL-AnalysisSurvey
migration: MIG-2026_12_15_000009
status: declared
sources:
  - database/migrations/2026_12_15_000009_create_reproducibility_and_audit_tables.rs
  - src/models (Modelo AnalysisSurvey)
verified_against_code: false
related: [ENT-analysis, ENT-survey]
---

# ENT-analysis_survey — `analysis_surveys`

**Resumen.** Vínculo N:M entre análisis y encuesta. Tiene modelo propio (`AnalysisSurvey`) y se declara como `HasMany` desde `Analysis`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `analysis_surveys` (`TBL-analysis_surveys`) |
| Modelo | `AnalysisSurvey` (`MDL-AnalysisSurvey`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000009` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `analysis_id` | foreign_id | No | — | FK → `analyses.id` CASCADE ON DELETE |
| `survey_id` | foreign_id | No | — | FK → `surveys.id` CASCADE ON DELETE; INDEX |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-analysis_surveys.analysis_id` | `analysis_id` | `TBL-analyses.id` | CASCADE | `CON-analysis_surveys-analysis_id_survey_id` (primero) | No |
| `FK-analysis_surveys.survey_id` | `survey_id` | `TBL-surveys.id` | CASCADE | `IDX-analysis_surveys-survey_id` | No |

## Relaciones declaradas (`AnalysisSurvey`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-AnalysisSurvey-analysis` | `analysis` | BelongsTo | `MDL-Analysis` | `analysis_surveys.analysis_id` |
| `REL-AnalysisSurvey-survey` | `survey` | BelongsTo | `MDL-Survey` | `analysis_surveys.survey_id` |

Inversa en `Analysis`: `REL-Analysis-surveys` (`HasMany AnalysisSurvey`).

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-analysis_surveys-analysis_id_survey_id` — UNIQUE (`analysis_id`, `survey_id`)
- `IDX-analysis_surveys-survey_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-008` — `Survey` no declara `analyses`.
- `[inferred]` `survey_id` es `CASCADE` (a diferencia de `dataset_version_id` en `analysis_dataset_versions`, que es `RESTRICT`): borrar físicamente una encuesta elimina sus vínculos con análisis sin bloquearse.
- `GAP-030` — ambos `CASCADE` no se disparan con soft delete de `analyses`/`surveys`.
