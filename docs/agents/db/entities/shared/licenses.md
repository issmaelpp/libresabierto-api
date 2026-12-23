---
id: ENT-license
type: entity
domain: DOM-shared
table: TBL-licenses
model: MDL-License
migration: MIG-2026_12_15_000004
status: declared
sources:
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - src/models (Modelo License)
verified_against_code: false
related: [ENT-dataset]
---

# ENT-license — `licenses`

**Resumen.** Licencia de uso de datasets, con identificador SPDX y flags de permisos.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `licenses` (`TBL-licenses`) |
| Modelo | `License` (`MDL-License`) |
| Dominio | `DOM-shared` |
| Migración | `MIG-2026_12_15_000004` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `name` | string | No | — | |
| `spdx_id` | string | Sí | — | UNIQUE (`CON-licenses-spdx_id`) |
| `url` | string | Sí | — | |
| `allows_commercial_use` | boolean | No | `true` | |
| `allows_modifications` | boolean | No | `true` | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

Ninguna saliente.

## Relaciones declaradas (`License`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-License-datasets` | `datasets` | HasMany | `MDL-Dataset` | `datasets.license_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-dataset` | `FK-datasets.license_id` | NULL | Sí (`REL-License-datasets`) |

## Restricciones e índices

- `CON-licenses-spdx_id` — UNIQUE (`spdx_id`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `spdx_id` es nullable y tiene UNIQUE. En PostgreSQL se permiten múltiples `NULL`, por lo que puede haber varias licencias sin SPDX (`derived`).
- `[inferred]` `allows_commercial_use` y `allows_modifications` modelan permisos booleanos simples; no hay columna de atribución ni share-alike.
