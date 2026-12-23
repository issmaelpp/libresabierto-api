---
id: ENT-dataset_version
type: entity
domain: DOM-open-data
table: TBL-dataset_versions
model: MDL-DatasetVersion
migration: MIG-2026_12_15_000004
status: declared
sources:
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - database/migrations/2026_12_15_000011_add_lineage_to_dataset_versions.rs
  - src/models (Modelo DatasetVersion)
verified_against_code: false
related: [ENT-dataset, ENT-user, ENT-dataset_resource, ENT-analysis_dataset_version, ENT-dataset_version]
---

# ENT-dataset_version — `dataset_versions`

**Resumen.** Versión etiquetada de un dataset, con autor, fecha de publicación y enlace opcional a su versión predecesora (`previous_version_id`). Contiene recursos (`dataset_resources`).

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `dataset_versions` (`TBL-dataset_versions`) |
| Modelo | `DatasetVersion` (`MDL-DatasetVersion`) |
| Dominio | `DOM-open-data` |
| Migración | `MIG-2026_12_15_000004` + `MIG-2026_12_15_000011` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `dataset_id` | foreign_id | No | — | FK → `datasets.id` CASCADE ON DELETE |
| `created_by_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `version_label` | string | No | — | |
| `description` | text | Sí | — | |
| `published_at` | timestamp | Sí | — | |
| `previous_version_id` | foreign_id | Sí | — | FK → `dataset_versions.id` RESTRICT ON DELETE; INDEX (`MIG-2026_12_15_000011`) |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-dataset_versions.dataset_id` | `dataset_id` | `TBL-datasets.id` | CASCADE | `CON-dataset_versions-dataset_id_version_label` (primero) | No |
| `FK-dataset_versions.created_by_id` | `created_by_id` | `TBL-users.id` | RESTRICT | `IDX-dataset_versions-created_by_id` | No |
| `FK-dataset_versions.previous_version_id` | `previous_version_id` | `TBL-dataset_versions.id` | RESTRICT | `IDX-dataset_versions-previous_version_id` | Sí |

## Relaciones declaradas (`DatasetVersion`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-DatasetVersion-dataset` | `dataset` | BelongsTo | `MDL-Dataset` | `dataset_versions.dataset_id` |
| `REL-DatasetVersion-created_by` | `created_by` | BelongsTo | `MDL-User` | `dataset_versions.created_by_id` |
| `REL-DatasetVersion-previous_version` | `previous_version` | BelongsTo, opcional | `MDL-DatasetVersion` | `dataset_versions.previous_version_id` |
| `REL-DatasetVersion-next_versions` | `next_versions` | HasMany | `MDL-DatasetVersion` | `foreign_key = previous_version_id` |
| `REL-DatasetVersion-resources` | `resources` | HasMany | `MDL-DatasetResource` | `dataset_resources.dataset_version_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-dataset` | `FK-dataset_versions.dataset_id` | CASCADE | Sí (`REL-Dataset-versions`) |
| `ENT-user` | `FK-dataset_versions.created_by_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-dataset_resource` | `FK-dataset_resources.dataset_version_id` | CASCADE | Sí (`REL-DatasetVersion-resources`) |
| `ENT-analysis_dataset_version` | `FK-analysis_dataset_versions.dataset_version_id` | RESTRICT | **No** → `GAP-008` |
| `ENT-dataset_version` | `FK-dataset_versions.previous_version_id` | RESTRICT | Sí (`REL-DatasetVersion-next_versions`) |

## Restricciones e índices

- `CON-dataset_versions-dataset_id_version_label` — UNIQUE (`dataset_id`, `version_label`)
- `IDX-dataset_versions-dataset_id_published_at` — (`dataset_id`, `published_at`)
- `IDX-dataset_versions-created_by_id`
- `IDX-dataset_versions-previous_version_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-008` — `DatasetVersion` no declara `analyses`, pese a `analysis_dataset_versions.dataset_version_id` (`RESTRICT`).
- `GAP-030` — `dataset_id` es `CASCADE` pero `datasets` usa soft delete: las versiones no se borran al borrar lógicamente un dataset.
- `[inferred]` `version_label` es libre; no se valida formato semver ni unicidad por dataset salvo el UNIQUE compuesto.
- `[inferred]` `DatasetVersion` no tiene `deleted_at`; si se necesita historial de versiones el borrado es físico salvo que `analysis_dataset_versions` o `dataset_versions.previous_version_id` lo bloquee por `RESTRICT`.
- `[inferred]` `previous_version_id` es opcional y autorreferente; la fuente no impide ciclos ni exige que la versión predecesora pertenezca al mismo dataset.
