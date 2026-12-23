---
id: ENT-organization
type: entity
domain: DOM-shared
table: TBL-organizations
model: MDL-Organization
migration: MIG-2026_12_15_000004
status: declared
sources:
  - database/migrations/2026_12_15_000004_create_open_data_tables.rs
  - src/models (Modelo Organization)
verified_against_code: false
related: [ENT-source, ENT-dataset, ENT-information_request]
---

# ENT-organization — `organizations`

**Resumen.** Organización (estatal, municipio, universidad, ONG, internacional, comunidad) con jerarquía `parent_id`. Referenciada por fuentes, datasets y pedidos de información.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `organizations` (`TBL-organizations`) |
| Modelo | `Organization` (`MDL-Organization`) |
| Dominio | `DOM-shared` |
| Migración | `MIG-2026_12_15_000004` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `name` | string | No | — | |
| `slug` | string | No | — | UNIQUE parcial `CON-organizations_slug_active_unique` (`slug`) WHERE `deleted_at IS NULL` |
| `kind` | enum | No | `other` | `ENM-organizations_kind` |
| `parent_id` | foreign_id | Sí | — | FK → `organizations.id` NULL ON DELETE; INDEX |
| `website` | string | Sí | — | |
| `description` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-organizations.parent_id` | `parent_id` | `TBL-organizations.id` | NULL | `IDX-organizations-parent_id` | Sí |

## Relaciones declaradas (`Organization`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Organization-datasets` | `datasets` | HasMany | `MDL-Dataset` | `datasets.organization_id` |
| `REL-Organization-parent` | `parent` | BelongsTo, opcional | `MDL-Organization` | `organizations.parent_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-organization` | `FK-organizations.parent_id` | NULL | Sí (`REL-Organization-parent`) |
| `ENT-dataset` | `FK-datasets.organization_id` | NULL | Sí (`REL-Organization-datasets`) |
| `ENT-source` | `FK-sources.organization_id` | NULL | **No** → `GAP-006` |
| `ENT-information_request` | `FK-information_requests.organization_id` | RESTRICT | **No** → `GAP-006` |

## Restricciones e índices

- `CON-organizations_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`
- `IDX-organizations-parent_id`

## Enumeraciones

- `ENM-organizations_kind`: `state`, `municipality`, `university`, `ngo`, `international`, `community`, `other` (default `other`)

## Vacíos y notas

- `GAP-006` — falta en `Organization`: `sources`, `information_requests` y `children` (solo declara `parent`).
- `GAP-030` — `information_requests.organization_id` es `RESTRICT` pero `organizations` usa soft delete: el borrado lógico no se bloquea.
- `[inferred]` `parent_id` forma una jerarquía sin control de ciclos en el esquema.
- `[inferred]` El dominio `DOM-shared` se asignó por uso transversal; la tabla se crea en la migración de datos abiertos.
