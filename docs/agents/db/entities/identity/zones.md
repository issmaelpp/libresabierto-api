---
id: ENT-zone
type: entity
domain: DOM-identity
table: TBL-zones
model: MDL-Zone
migration: MIG-2026_12_15_000001
status: declared
sources:
  - database/migrations/2026_12_15_000001_create_zones_and_extend_users.rs
  - src/models (Modelo Zone)
verified_against_code: false
related: [ENT-user, ENT-dataset, ENT-survey, ENT-analysis, ENT-survey_answer]
---

# ENT-zone — `zones`

**Resumen.** Zona territorial jerárquica (ciudad, barrio, zona rural). Referenciada por usuarios, datasets, encuestas, análisis y respuestas de encuesta.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `zones` (`TBL-zones`) |
| Modelo | `Zone` (`MDL-Zone`) |
| Dominio | `DOM-identity` |
| Migración | `MIG-2026_12_15_000001` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `name` | string | No | — | |
| `slug` | string | No | — | UNIQUE parcial `CON-zones_slug_active_unique` (`slug`) WHERE `deleted_at IS NULL` |
| `kind` | enum | No | `other` | `ENM-zones_kind` |
| `parent_id` | foreign_id | Sí | — | FK → `zones.id` NULL ON DELETE; INDEX |
| `description` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-zones.parent_id` | `parent_id` | `TBL-zones.id` | NULL | `IDX-zones-parent_id` | Sí |

## Relaciones declaradas (`Zone`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Zone-users` | `users` | HasMany | `MDL-User` | `users.zone_id` |
| `REL-Zone-parent` | `parent` | BelongsTo, opcional | `MDL-Zone` | `zones.parent_id` |
| `REL-Zone-children` | `children` | HasMany | `MDL-Zone` | `foreign_key = parent_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-users.zone_id` | NULL | Sí (`REL-Zone-users`) |
| `ENT-zone` | `FK-zones.parent_id` | NULL | Sí (`REL-Zone-children`) |
| `ENT-dataset` | `FK-datasets.zone_id` | NULL | **No** → `GAP-003` |
| `ENT-survey` | `FK-surveys.zone_id` | NULL | **No** → `GAP-003` |
| `ENT-analysis` | `FK-analyses.zone_id` | NULL | **No** → `GAP-003` |
| `ENT-survey_answer` | `FK-survey_answers.zone_id` | RESTRICT | **No** → `GAP-003` |

## Restricciones e índices

- `CON-zones_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`
- `IDX-zones-parent_id`
- `IDX-zones-name_deleted_at` — (`name`, `deleted_at`)

## Enumeraciones

- `ENM-zones_kind`: `city`, `neighborhood`, `rural_area`, `other` (default `other`)

## Vacíos y notas

- `GAP-003` — `Zone` no declara `datasets`, `surveys`, `analyses` ni `survey_answers`, pese a existir FKs.
- `GAP-030` — `datasets.zone_id`, `surveys.zone_id` y `analyses.zone_id` son `NULL ON DELETE`; con soft delete de `zones` el `SET NULL` no se ejecuta.
- `[inferred]` `parent_id` permite árboles de profundidad arbitraria; no hay restricción que impida ciclos.
- `[inferred]` `zones.kind` y `users.zone_id` son `DOM-identity`; las demás referencias cruzan a otros dominios.
