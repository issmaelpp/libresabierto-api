---
id: ENT-dataset_resource
type: entity
domain: DOM-open-data
table: TBL-dataset_resources
model: MDL-DatasetResource
migration: MIG-2026_12_15_000004
status: declared
sources:
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - src/models (Modelo DatasetResource)
verified_against_code: false
related: [ENT-dataset_version]
---

# ENT-dataset_resource — `dataset_resources`

**Resumen.** Recurso/archivo descargable de una versión de dataset, con formato, tamaño y checksum.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `dataset_resources` (`TBL-dataset_resources`) |
| Modelo | `DatasetResource` (`MDL-DatasetResource`) |
| Dominio | `DOM-open-data` |
| Migración | `MIG-2026_12_15_000004` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `dataset_version_id` | foreign_id | No | — | FK → `dataset_versions.id` CASCADE ON DELETE |
| `name` | string | No | — | |
| `description` | text | Sí | — | |
| `format` | enum | No | `other` | `ENM-dataset_resources_format` |
| `mime_type` | string | Sí | — | |
| `storage_path` | string | Sí | — | |
| `download_url` | string | Sí | — | |
| `size_bytes` | big_integer | Sí | — | |
| `checksum` | string | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-dataset_resources.dataset_version_id` | `dataset_version_id` | `TBL-dataset_versions.id` | CASCADE | `IDX-dataset_resources-dataset_version_id_format` | No |

## Relaciones declaradas (`DatasetResource`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-DatasetResource-dataset_version` | `dataset_version` | BelongsTo | `MDL-DatasetVersion` | `dataset_resources.dataset_version_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-dataset_resources-dataset_version_id_format` — (`dataset_version_id`, `format`)

## Enumeraciones

- `ENM-dataset_resources_format`: `csv`, `json`, `xlsx`, `pdf`, `geojson`, `xml`, `other` (default `other`)

## Vacíos y notas

- `GAP-032` — `storage_path` y `download_url` ambos nulos: el esquema no exige ubicación de descarga.
- `[inferred]` `checksum` sin unicidad ni algoritmo especificado; `mime_type` sin validación.
- `[inferred]` sin soft delete: borrar una versión de dataset (`CASCADE`) elimina sus recursos físicamente.
