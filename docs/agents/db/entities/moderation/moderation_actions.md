---
id: ENT-moderation_action
type: entity
domain: DOM-moderation
table: TBL-moderation_actions
model: MDL-ModerationAction
migration: MIG-2026_12_15_000008
status: declared
sources:
  - database/migrations/2026_12_15_000008_create_moderation_tables.rs
  - src/models (Modelo ModerationAction)
verified_against_code: false
related: [ENT-user, ENT-report]
---

# ENT-moderation_action — `moderation_actions`

**Resumen.** Acción de un moderador (`warn`, `hide`, `restore`, `suspend_user`, `unsuspend_user`, `dismiss_report`), opcionalmente asociada a un reporte, con objetivo polimórfico.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `moderation_actions` (`TBL-moderation_actions`) |
| Modelo | `ModerationAction` (`MDL-ModerationAction`) |
| Dominio | `DOM-moderation` |
| Migración | `MIG-2026_12_15_000008` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `moderator_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE |
| `report_id` | foreign_id | Sí | — | FK → `reports.id` NULL ON DELETE; INDEX |
| `target_type` | enum | No | — | `ENM-moderation_actions_target_type` |
| `target_id` | big_integer | No | — | |
| `action_type` | enum | No | — | `ENM-moderation_actions_action_type` |
| `reason` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-moderation_actions.moderator_id` | `moderator_id` | `TBL-users.id` | RESTRICT | `IDX-moderation_actions-moderator_id_created_at` | No |
| `FK-moderation_actions.report_id` | `report_id` | `TBL-reports.id` | NULL | INDEX en columna (`GAP-035`) | Sí |

No hay FK para `target_type` + `target_id` (`GAP-016`).

## Relaciones declaradas (`ModerationAction`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ModerationAction-moderator` | `moderator` | BelongsTo | `MDL-User` | `moderation_actions.moderator_id` |
| `REL-ModerationAction-report` | `report` | BelongsTo, opcional | `MDL-Report` | `moderation_actions.report_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-moderation_actions.moderator_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-report` | `FK-moderation_actions.report_id` | NULL | **No** → `GAP-012` |

## Restricciones e índices

- `IDX-moderation_actions-moderator_id_created_at` — (`moderator_id`, `created_at`)
- `IDX-moderation_actions-target_type_target_id` — (`target_type`, `target_id`)
- INDEX de columna en `report_id` (`GAP-035`)

## Enumeraciones

- `ENM-moderation_actions_target_type`: `article`, `article_comment`, `analysis`, `analysis_comment`, `analysis_claim`, `dataset`, `user` (sin default; mismos valores que `ENM-reports_target_type`)
- `ENM-moderation_actions_action_type`: `warn`, `hide`, `restore`, `suspend_user`, `unsuspend_user`, `dismiss_report` (sin default)

## Vacíos y notas

- `GAP-016` — polimórfico manual sin relación `morphTo`.
- `GAP-024` — sin soft delete: una acción de moderación no puede retirarse lógicamente.
- `GAP-012` — `Report` no declara `actions`.
- `GAP-035` — `report_id` tiene INDEX en columna pero no en el bloque de índices.
- `[inferred]` `dismiss_report` como acción y `reports.status = dismissed` están duplicados como conceptos; el esquema no los sincroniza.
- `[inferred]` `target_type`/`target_id` se registran aun cuando `report_id` ya identifica el objetivo; pueden divergir.
