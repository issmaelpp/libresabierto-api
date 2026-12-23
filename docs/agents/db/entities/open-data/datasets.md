---
id: ENT-dataset
type: entity
domain: DOM-open-data
table: TBL-datasets
model: MDL-Dataset
migration: MIG-2026_12_15_000004
status: declared
sources:
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - database/migrations/2026_12_15_000005_create_information_requests_tables.rs
  - database/migrations/2026_12_15_000009_create_reproducibility_and_audit_tables.rs
  - src/models (Modelo Dataset)
verified_against_code: false
related: [ENT-user, ENT-organization, ENT-license, ENT-zone, ENT-category, ENT-information_request, ENT-dataset_version, ENT-tag, ENT-dataset_tag]
---

# ENT-dataset — `datasets`

**Resumen.** Conjunto de datos publicable. Tiene propietario, organización, licencia, zona, categoría y (desde `MIG-2026_12_15_000009`) posible pedido de información de origen. Versiones en `dataset_versions`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `datasets` (`TBL-datasets`) |
| Modelo | `Dataset` (`MDL-Dataset`) |
| Dominio | `DOM-open-data` |
| Migración original | `MIG-2026_12_15_000004` |
| Extensión | `MIG-2026_12_15_000009` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK | Origen |
|---|---|---|---|---|---|
| `id` | id (PK) | No | — | PK | `MIG-2026_12_15_000004` |
| `owner_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX | `MIG-2026_12_15_000004` |
| `organization_id` | foreign_id | Sí | — | FK → `organizations.id` NULL ON DELETE | `MIG-2026_12_15_000004` |
| `license_id` | foreign_id | Sí | — | FK → `licenses.id` NULL ON DELETE; INDEX | `MIG-2026_12_15_000004` |
| `zone_id` | foreign_id | Sí | — | FK → `zones.id` NULL ON DELETE | `MIG-2026_12_15_000004` |
| `category_id` | foreign_id | Sí | — | FK → `categories.id` NULL ON DELETE; INDEX | `MIG-2026_12_15_000004` |
| `title` | string | No | — | | `MIG-2026_12_15_000004` |
| `slug` | string | No | — | UNIQUE parcial `CON-datasets_slug_active_unique` (`slug`) WHERE `deleted_at IS NULL` | `MIG-2026_12_15_000004` |
| `description` | text | Sí | — | | `MIG-2026_12_15_000004` |
| `status` | enum | No | `draft` | `ENM-datasets_status` | `MIG-2026_12_15_000004` |
| `periodicity` | enum | No | `unknown` | `ENM-datasets_periodicity` | `MIG-2026_12_15_000004` |
| `origin` | enum | No | `other` | `ENM-datasets_origin` | `MIG-2026_12_15_000004` |
| `source_url` | string | Sí | — | | `MIG-2026_12_15_000004` |
| `published_at` | timestamp | Sí | — | | `MIG-2026_12_15_000004` |
| `hidden_at` | timestamp | Sí | — | | `MIG-2026_12_15_000004` |
| `created_at` | timestamp | Sí | — | `timestamps()` | `MIG-2026_12_15_000004` |
| `updated_at` | timestamp | Sí | — | `timestamps()` | `MIG-2026_12_15_000004` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` | `MIG-2026_12_15_000004` |
| `information_request_id` | foreign_id | Sí | — | FK → `information_requests.id` NULL ON DELETE; INDEX | `MIG-2026_12_15_000009` |

Nota: la fuente lista `deleted_at` dentro del bloque de `MIG-2026_12_15_000004`; solo `information_request_id` es extensión posterior.

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-datasets.owner_id` | `owner_id` | `TBL-users.id` | RESTRICT | INDEX en columna (`GAP-035`) | No |
| `FK-datasets.organization_id` | `organization_id` | `TBL-organizations.id` | NULL | INDEX en columna (`GAP-035`) | Sí |
| `FK-datasets.license_id` | `license_id` | `TBL-licenses.id` | NULL | INDEX en columna (`GAP-035`) | Sí |
| `FK-datasets.zone_id` | `zone_id` | `TBL-zones.id` | NULL | INDEX en columna (`GAP-035`) | Sí |
| `FK-datasets.category_id` | `category_id` | `TBL-categories.id` | NULL | INDEX en columna (`GAP-035`) | Sí |
| `FK-datasets.information_request_id` | `information_request_id` | `TBL-information_requests.id` | NULL | INDEX en columna (`GAP-035`) | Sí |

## Relaciones declaradas (`Dataset`)

| REL-ID | Nombre | Tipo | Destino | FK / pivote |
|---|---|---|---|---|
| `REL-Dataset-owner` | `owner` | BelongsTo | `MDL-User` | `datasets.owner_id` |
| `REL-Dataset-organization` | `organization` | BelongsTo, opcional | `MDL-Organization` | `datasets.organization_id` |
| `REL-Dataset-license` | `license` | BelongsTo, opcional | `MDL-License` | `datasets.license_id` |
| `REL-Dataset-zone` | `zone` | BelongsTo, opcional | `MDL-Zone` | `datasets.zone_id` |
| `REL-Dataset-category` | `category` | BelongsTo, opcional | `MDL-Category` | `datasets.category_id` |
| `REL-Dataset-information_request` | `information_request` | BelongsTo, opcional | `MDL-InformationRequest` | `datasets.information_request_id` |
| `REL-Dataset-versions` | `versions` | HasMany | `MDL-DatasetVersion` | `dataset_versions.dataset_id` |
| `REL-Dataset-tags` | `tags` | BelongsToMany | `MDL-Tag` | pivote `dataset_tag` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-datasets.owner_id` | RESTRICT | Sí (`REL-Dataset-owner` ↔ `REL-User-datasets`) |
| `ENT-organization` | `FK-datasets.organization_id` | NULL | Sí (`REL-Organization-datasets`) |
| `ENT-license` | `FK-datasets.license_id` | NULL | Sí (`REL-License-datasets`) |
| `ENT-dataset_version` | `FK-dataset_versions.dataset_id` | CASCADE | Sí (`REL-Dataset-versions`) |
| `ENT-dataset_tag` | `FK-dataset_tag.dataset_id` | CASCADE | Sí (`REL-Dataset-tags`) |
| `ENT-zone` | `FK-datasets.zone_id` | NULL | **No** → `GAP-003` |
| `ENT-category` | `FK-datasets.category_id` | NULL | **No** → `GAP-002` |
| `ENT-information_request` | `FK-datasets.information_request_id` | NULL | **No** → `GAP-007` |

## Restricciones e índices

- `CON-datasets_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`
- `IDX-datasets-status_published_at` — (`status`, `published_at`)
- `IDX-datasets-organization_id_status` — (`organization_id`, `status`)
- `IDX-datasets-zone_id_status` — (`zone_id`, `status`)
- INDEX de columna en `owner_id`, `license_id`, `category_id`, `information_request_id` (`GAP-035`)

## Enumeraciones

- `ENM-datasets_status`: `draft`, `published`, `archived` (default `draft`)
- `ENM-datasets_periodicity`: `unknown`, `daily`, `weekly`, `monthly`, `quarterly`, `yearly`, `irregular`, `static` (default `unknown`)
- `ENM-datasets_origin`: `official_publication`, `information_request`, `community_collected`, `survey_derived`, `derived`, `other` (default `other`)

## Vacíos y notas

- `GAP-008` — `Dataset` no declara acceso a análisis; se llega por `dataset_versions` → `analysis_dataset_versions`.
- `GAP-030` — `datasets` tiene soft delete; ningún FK hacia sus hijos (`dataset_versions`, `dataset_tag`) se dispara con borrado lógico.
- `[inferred]` `origin = information_request` y `information_request_id` no están acoplados por el esquema: puede haber origin `information_request` sin FK y viceversa.
- `[inferred]` `hidden_at` es independiente de `status` y `deleted_at`.
