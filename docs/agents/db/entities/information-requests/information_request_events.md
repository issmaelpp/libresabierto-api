---
id: ENT-information_request_event
type: entity
domain: DOM-information-requests
table: TBL-information_request_events
model: MDL-InformationRequestEvent
migration: MIG-2026_12_15_000005
status: declared
sources:
  - database/migrations/2026_12_15_000005_create_information_requests_tables.rs
  - src/models (Modelo InformationRequestEvent)
verified_against_code: false
related: [ENT-information_request, ENT-user]
---

# ENT-information_request_event — `information_request_events`

**Resumen.** Bitácora de eventos de un pedido de información (cambios de estado y notas), con autor y fecha de ocurrencia.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `information_request_events` (`TBL-information_request_events`) |
| Modelo | `InformationRequestEvent` (`MDL-InformationRequestEvent`) |
| Dominio | `DOM-information-requests` |
| Migración | `MIG-2026_12_15_000005` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `information_request_id` | foreign_id | No | — | FK → `information_requests.id` CASCADE ON DELETE |
| `created_by_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `kind` | enum | No | — | `ENM-information_request_events_kind` |
| `occurred_at` | timestamp | No | — | |
| `note` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-information_request_events.information_request_id` | `information_request_id` | `TBL-information_requests.id` | CASCADE | `IDX-information_request_events-information_request_id_occurred_at` | No |
| `FK-information_request_events.created_by_id` | `created_by_id` | `TBL-users.id` | RESTRICT | `IDX-information_request_events-created_by_id` | No |

## Relaciones declaradas (`InformationRequestEvent`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-InformationRequestEvent-information_request` | `information_request` | BelongsTo | `MDL-InformationRequest` | `information_request_events.information_request_id` |
| `REL-InformationRequestEvent-created_by` | `created_by` | BelongsTo | `MDL-User` | `information_request_events.created_by_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-information_request_events-information_request_id_occurred_at` — (`information_request_id`, `occurred_at`)
- `IDX-information_request_events-created_by_id`

## Enumeraciones

- `ENM-information_request_events_kind`: `submitted`, `acknowledged`, `partially_answered`, `answered`, `rejected`, `appealed`, `closed`, `note` (sin default)

## Vacíos y notas

- `GAP-007` — `InformationRequest` no declara `events`.
- `GAP-001` — `User` no declara `information_request_events` (por `created_by_id`).
- `GAP-030` — `CASCADE` con soft delete del padre: los eventos persisten.
- `[inferred]` El valor `note` permite eventos sin cambio de estado; los valores de `kind` coinciden parcialmente con `ENM-information_requests_status` más `note`.
