---
id: ENT-analysis_visualization
type: entity
domain: DOM-analysis
table: TBL-analysis_visualizations
model: MDL-AnalysisVisualization
migration: MIG-2026_12_15_000007
status: declared
sources:
  - database/migrations/2026_12_15_000007_create_analysis_tables.rs
  - src/models (Modelo AnalysisVisualization)
verified_against_code: false
related: [ENT-analysis]
---

# ENT-analysis_visualization — `analysis_visualizations`

**Resumen.** Visualización asociada a un análisis: título, tipo de gráfico, configuración JSON y URL de origen opcional.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `analysis_visualizations` (`TBL-analysis_visualizations`) |
| Modelo | `AnalysisVisualization` (`MDL-AnalysisVisualization`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000007` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `analysis_id` | foreign_id | No | — | FK → `analyses.id` CASCADE ON DELETE |
| `title` | string | No | — | |
| `description` | text | Sí | — | |
| `chart_type` | string | No | — | |
| `configuration` | json | Sí | — | |
| `source_url` | string | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-analysis_visualizations.analysis_id` | `analysis_id` | `TBL-analyses.id` | CASCADE | `IDX-analysis_visualizations-analysis_id_created_at` | No |

## Relaciones declaradas (`AnalysisVisualization`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-AnalysisVisualization-analysis` | `analysis` | BelongsTo | `MDL-Analysis` | `analysis_visualizations.analysis_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-analysis_visualizations-analysis_id_created_at` — (`analysis_id`, `created_at`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `[inferred]` `chart_type` es `string` libre, no enum; no se documentan valores válidos.
- `[inferred]` `configuration` es `json` nullable sin esquema declarado.
- `[inferred]` `source_url` no se valida; no hay relación con `dataset_resources` ni `sources`.
- `GAP-030` — `CASCADE` con `analyses` soft delete.
