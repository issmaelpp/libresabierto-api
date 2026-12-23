---
id: DOM-open-data
type: domain
tables: [datasets, dataset_versions, dataset_resources, dataset_tag]
status: derived
updated: 2026-12-23
---

# `DOM-open-data` — Datos abiertos

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `datasets` | `ENT-dataset` | `Dataset` | `MIG-2026_12_15_000004` + `MIG-2026_12_15_000009` | `db/entities/open-data/datasets.md` |
| `dataset_versions` | `ENT-dataset_version` | `DatasetVersion` | `MIG-2026_12_15_000004` + `MIG-2026_12_15_000011` | `db/entities/open-data/dataset_versions.md` |
| `dataset_resources` | `ENT-dataset_resource` | `DatasetResource` | `MIG-2026_12_15_000004` | `db/entities/open-data/dataset_resources.md` |
| `dataset_tag` | `ENT-dataset_tag` | — (pivote) | `MIG-2026_12_15_000004` | `db/entities/open-data/dataset_tag.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ DATASETS : owner_id
    ORGANIZATIONS |o--o{ DATASETS : organization_id
    LICENSES |o--o{ DATASETS : license_id
    ZONES |o--o{ DATASETS : zone_id
    CATEGORIES |o--o{ DATASETS : category_id
    INFORMATION_REQUESTS |o--o{ DATASETS : information_request_id
    DATASETS ||--o{ DATASET_VERSIONS : dataset_id
    DATASET_VERSIONS |o--o{ DATASET_VERSIONS : previous_version_id
    USERS ||--o{ DATASET_VERSIONS : created_by_id
    DATASET_VERSIONS ||--o{ DATASET_RESOURCES : dataset_version_id
    DATASETS }o--o{ TAGS : dataset_tag
    DATASET_VERSIONS ||--o{ ANALYSIS_DATASET_VERSIONS : dataset_version_id
```

## Puntos de atención

- `datasets` es el objeto de publicación; `dataset_versions` la versión inmutable; `dataset_resources` el archivo.
- `dataset_versions` tiene UNIQUE (`dataset_id`, `version_label`) y `previous_version_id` opcional autorreferente (`RESTRICT`) para linaje.
- `dataset_resources.format` enum con default `other`; `storage_path` y `download_url` ambos opcionales (`GAP-032`).
- `datasets.information_request_id` (`NULL ON DELETE`) enlaza con `ENT-information_request`.
- `Dataset` no declara acceso a análisis (`GAP-008`); `DatasetVersion` tampoco.
- `datasets.slug` único parcial `WHERE deleted_at IS NULL`; `datasets` tiene soft delete, hijos no.
