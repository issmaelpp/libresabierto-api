---
id: ENT-analysis_dataset_version
type: pivot
domain: DOM-analysis
table: TBL-analysis_dataset_versions
model: MDL-AnalysisDatasetVersion
migration: MIG-2026_12_15_000009
status: declared
sources:
  - database/migrations/2026_12_15_000009_create_reproducibility_and_audit_tables.rs
  - src/models (Modelo AnalysisDatasetVersion)
verified_against_code: false
related: [ENT-analysis, ENT-dataset_version, ENT-dataset]
---

# ENT-analysis_dataset_version — `analysis_dataset_versions`

**Resumen.** Vínculo N:M entre análisis y versión de dataset para reproducibilidad. Tiene modelo propio (`AnalysisDatasetVersion`) y se declara como `HasMany` desde `Analysis`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `analysis_dataset_versions` (`TBL-analysis_dataset_versions`) |
| Modelo | `AnalysisDatasetVersion` (`MDL-AnalysisDatasetVersion`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000009` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `analysis_id` | foreign_id | No | — | FK → `analyses.id` CASCADE ON DELETE |
| `dataset_version_id` | foreign_id | No | — | FK → `dataset_versions.id` RESTRICT ON DELETE; INDEX |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-analysis_dataset_versions.analysis_id` | `analysis_id` | `TBL-analyses.id` | CASCADE | `CON-analysis_dataset_versions-analysis_id_dataset_version_id` (primero) | No |
| `FK-analysis_dataset_versions.dataset_version_id` | `dataset_version_id` | `TBL-dataset_versions.id` | RESTRICT | `IDX-analysis_dataset_versions-dataset_version_id` | No |

## Relaciones declaradas (`AnalysisDatasetVersion`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-AnalysisDatasetVersion-analysis` | `analysis` | BelongsTo | `MDL-Analysis` | `analysis_dataset_versions.analysis_id` |
| `REL-AnalysisDatasetVersion-dataset_version` | `dataset_version` | BelongsTo | `MDL-DatasetVersion` | `analysis_dataset_versions.dataset_version_id` |

Inversa en `Analysis`: `REL-Analysis-dataset_versions` (`HasMany AnalysisDatasetVersion`).

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-analysis_dataset_versions-analysis_id_dataset_version_id` — UNIQUE (`analysis_id`, `dataset_version_id`)
- `IDX-analysis_dataset_versions-dataset_version_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-008` — `DatasetVersion` no declara `analyses`; para ir de versión a análisis hay que consultar este modelo.
- `GAP-030` — `analysis_id` `CASCADE` con `analyses` soft delete; `dataset_version_id` `RESTRICT` impide borrar físicamente una versión referenciada.
- `[inferred]` `created_at`/`updated_at` existen aunque el pivote no tiene atributos de negocio.
- `[inferred]` La reproducibilidad se garantiza a nivel de versión, no de dataset; un análisis puede fijar varias versiones del mismo dataset sin restricción adicional (solo por `(analysis_id, dataset_version_id)`).
