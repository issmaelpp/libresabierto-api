---
id: ENT-reputation_event
type: entity
domain: DOM-reputation
table: TBL-reputation_events
model: MDL-ReputationEvent
migration: MIG-2026_12_15_000009
status: declared
sources:
  - database/migrations/2026_12_15_000009_create_reproducibility_and_audit_tables.rs
  - src/models (Modelo ReputationEvent)
verified_against_code: false
related: [ENT-user]
---

# ENT-reputation_event — `reputation_events`

**Resumen.** Movimiento de puntos de reputación de un usuario, con motivo y referencia libre `reference_type` + `reference_id`. Solo `created_at`; sin `updated_at` ni soft delete.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `reputation_events` (`TBL-reputation_events`) |
| Modelo | `ReputationEvent` (`MDL-ReputationEvent`) |
| Dominio | `DOM-reputation` |
| Migración | `MIG-2026_12_15_000009` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `user_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE |
| `points` | integer | No | — | |
| `reason` | enum | No | — | `ENM-reputation_events_reason` |
| `reference_type` | string | Sí | — | |
| `reference_id` | big_integer | Sí | — | |
| `created_at` | timestamp | No | `use_current()` | |

Nota de la fuente: esta tabla no define `updated_at` ni `deleted_at`; solo `created_at` con valor por defecto actual.

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-reputation_events.user_id` | `user_id` | `TBL-users.id` | RESTRICT | `IDX-reputation_events-user_id_created_at` (primero) | No |

## Relaciones declaradas (`ReputationEvent`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ReputationEvent-user` | `user` | BelongsTo | `MDL-User` | `reputation_events.user_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-reputation_events-user_id_created_at` — (`user_id`, `created_at`)

## Enumeraciones

- `ENM-reputation_events_reason`: `article_published`, `dataset_published`, `analysis_published`, `claim_confirmed`, `report_upheld`, `manual_adjustment`, `other` (sin default)

## Vacíos y notas

- `GAP-017` — `reference_type` es `string` (no enum) y no hay relación `morphTo`; los valores posibles y las tablas referenciadas no están documentados. `reference_id` además es nullable y no tiene índice sobre (`reference_type`, `reference_id`).
- `[inferred]` `points` admite valores negativos: no hay CHECK.
- `[inferred]` `reason = claim_confirmed` no tiene relación declarada con `analysis_claims`; la referencia debe guardarse manualmente.
- `GAP-030` — `user_id` `RESTRICT` impide borrado físico; `users` soft delete no se bloquea.
