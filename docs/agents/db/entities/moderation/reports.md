---
id: ENT-report
type: entity
domain: DOM-moderation
table: TBL-reports
model: MDL-Report
migration: MIG-2026_12_15_000008
status: declared
sources:
  - database/migrations/2026_12_15_000008_create_moderation_tables.rs
  - src/models (Modelo Report)
verified_against_code: false
related: [ENT-user, ENT-moderation_action]
---

# ENT-report — `reports`

**Resumen.** Reporte de un usuario sobre un objetivo identificado por `target_type` + `target_id` (referencia polimórfica manual). Estado, motivo y resolución.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `reports` (`TBL-reports`) |
| Modelo | `Report` (`MDL-Report`) |
| Dominio | `DOM-moderation` |
| Migración | `MIG-2026_12_15_000008` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `reporter_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE |
| `resolved_by_id` | foreign_id | Sí | — | FK → `users.id` NULL ON DELETE; INDEX |
| `target_type` | enum | No | — | `ENM-reports_target_type` |
| `target_id` | big_integer | No | — | |
| `reason` | enum | No | `other` | `ENM-reports_reason` |
| `details` | text | Sí | — | |
| `status` | enum | No | `pending` | `ENM-reports_status` |
| `resolved_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-reports.reporter_id` | `reporter_id` | `TBL-users.id` | RESTRICT | `CON-reports-reporter_id_target_type_target_id` (primero) | No |
| `FK-reports.resolved_by_id` | `resolved_by_id` | `TBL-users.id` | NULL | INDEX en columna (`GAP-035`) | Sí |

No hay FK para `target_type` + `target_id` (`GAP-016`).

## Relaciones declaradas (`Report`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Report-reporter` | `reporter` | BelongsTo | `MDL-User` | `reports.reporter_id` |
| `REL-Report-resolved_by` | `resolved_by` | BelongsTo, opcional | `MDL-User` | `reports.resolved_by_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-reports.reporter_id` | RESTRICT | Sí (`REL-User-reports`) |
| `ENT-user` | `FK-reports.resolved_by_id` | NULL | **No** → `GAP-001` |
| `ENT-moderation_action` | `FK-moderation_actions.report_id` | NULL | **No** → `GAP-012` |

Objetivos posibles según `target_type`: `article` → `ENT-article`, `article_comment` → `ENT-article_comment`, `analysis` → `ENT-analysis`, `analysis_comment` → `ENT-analysis_comment`, `analysis_claim` → `ENT-analysis_claim`, `dataset` → `ENT-dataset`, `user` → `ENT-user` (mapeo `derived`).

## Restricciones e índices

- `CON-reports-reporter_id_target_type_target_id` — UNIQUE (`reporter_id`, `target_type`, `target_id`)
- `IDX-reports-status_created_at` — (`status`, `created_at`)
- `IDX-reports-target_type_target_id` — (`target_type`, `target_id`)
- INDEX de columna en `resolved_by_id` (`GAP-035`)

## Enumeraciones

- `ENM-reports_target_type`: `article`, `article_comment`, `analysis`, `analysis_comment`, `analysis_claim`, `dataset`, `user` (sin default)
- `ENM-reports_reason`: `spam`, `misinformation`, `harassment`, `privacy`, `copyright`, `off_topic`, `other` (default `other`)
- `ENM-reports_status`: `pending`, `reviewing`, `resolved`, `dismissed` (default `pending`)

## Vacíos y notas

- `GAP-021` — UNIQUE (`reporter_id`, `target_type`, `target_id`) impide que un usuario vuelva a reportar el mismo objetivo tras un reporte resuelto o descartado.
- `GAP-016` — polimórfico manual sin relación `morphTo`; no hay integridad referencial sobre `target_id`, y borrar el objetivo deja reportes huérfanos.
- `GAP-012` — `Report` no declara `actions`.
- `GAP-024` — sin soft delete; borrar un reporte físicamente pone `moderation_actions.report_id` en NULL por `SET NULL`.
- `[inferred]` `resolved_at`/`resolved_by_id` deben calcularse en aplicación; no hay trigger ni CHECK que los exija según `status`.
