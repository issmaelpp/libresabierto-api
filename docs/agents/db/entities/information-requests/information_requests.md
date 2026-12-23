---
id: ENT-information_request
type: entity
domain: DOM-information-requests
table: TBL-information_requests
model: MDL-InformationRequest
migration: MIG-2026_12_15_000005
status: declared
sources:
  - database/migrations/2026_12_15_000005_create_information_requests_tables.rs
  - src/models (Modelo InformationRequest)
verified_against_code: false
related: [ENT-user, ENT-organization, ENT-information_request_document, ENT-information_request_event, ENT-dataset]
---

# ENT-information_request — `information_requests`

**Resumen.** Solicitud formal de acceso a información pública dirigida a una organización, con ciclo de estados, plazos y respuesta.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `information_requests` (`TBL-information_requests`) |
| Modelo | `InformationRequest` (`MDL-InformationRequest`) |
| Dominio | `DOM-information-requests` |
| Migración | `MIG-2026_12_15_000005` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `requester_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE |
| `organization_id` | foreign_id | No | — | FK → `organizations.id` RESTRICT ON DELETE |
| `reference_code` | string | Sí | — | |
| `subject` | string | No | — | |
| `request_body` | long_text | No | — | |
| `legal_basis` | string | Sí | — | |
| `status` | enum | No | `draft` | `ENM-information_requests_status` |
| `submitted_at` | timestamp | Sí | — | |
| `due_at` | timestamp | Sí | — | |
| `answered_at` | timestamp | Sí | — | |
| `appealed_at` | timestamp | Sí | — | |
| `public_url` | string | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-information_requests.requester_id` | `requester_id` | `TBL-users.id` | RESTRICT | `IDX-information_requests-requester_id_created_at` | No |
| `FK-information_requests.organization_id` | `organization_id` | `TBL-organizations.id` | RESTRICT | `IDX-information_requests-organization_id_status` | No |

## Relaciones declaradas (`InformationRequest`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-InformationRequest-requester` | `requester` | BelongsTo | `MDL-User` | `information_requests.requester_id` |
| `REL-InformationRequest-organization` | `organization` | BelongsTo | `MDL-Organization` | `information_requests.organization_id` |
| `REL-InformationRequest-documents` | `documents` | HasMany | `MDL-InformationRequestDocument` | `information_request_documents.information_request_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-information_request_document` | `FK-information_request_documents.information_request_id` | CASCADE | Sí (`REL-InformationRequest-documents`) |
| `ENT-user` | `FK-information_requests.requester_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-organization` | `FK-information_requests.organization_id` | RESTRICT | **No** → `GAP-006` |
| `ENT-information_request_event` | `FK-information_request_events.information_request_id` | CASCADE | **No** → `GAP-007` |
| `ENT-dataset` | `FK-datasets.information_request_id` | NULL | **No** → `GAP-007` |

## Restricciones e índices

- `IDX-information_requests-status_submitted_at` — (`status`, `submitted_at`)
- `IDX-information_requests-organization_id_status` — (`organization_id`, `status`)
- `IDX-information_requests-requester_id_created_at` — (`requester_id`, `created_at`)

## Enumeraciones

- `ENM-information_requests_status`: `draft`, `submitted`, `acknowledged`, `partially_answered`, `answered`, `rejected`, `no_response`, `appealed`, `closed` (default `draft`)

## Vacíos y notas

- `GAP-007` — `InformationRequest` no declara `events` ni `datasets`.
- `GAP-032` — `reference_code` es nullable y no tiene UNIQUE: no hay garantía de unicidad del código de referencia.
- `GAP-030` — `documents`/`events` son `CASCADE` pero `information_requests` usa soft delete: no se borran lógicamente.
- `[inferred]` Los timestamps `submitted_at`, `due_at`, `answered_at`, `appealed_at` no están acoplados por el esquema a `status`; la consistencia es responsabilidad de la aplicación.
- `[inferred]` `legal_basis` y `public_url` son texto libre; no hay validación de URL.
