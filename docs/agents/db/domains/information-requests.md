---
id: DOM-information-requests
type: domain
tables: [information_requests, information_request_documents, information_request_events]
status: derived
updated: 2026-12-18
---

# `DOM-information-requests` — Pedidos de información

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `information_requests` | `ENT-information_request` | `InformationRequest` | `MIG-2026_12_15_000005` | `db/entities/information-requests/information_requests.md` |
| `information_request_documents` | `ENT-information_request_document` | `InformationRequestDocument` | `MIG-2026_12_15_000005` | `db/entities/information-requests/information_request_documents.md` |
| `information_request_events` | `ENT-information_request_event` | `InformationRequestEvent` | `MIG-2026_12_15_000005` | `db/entities/information-requests/information_request_events.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ INFORMATION_REQUESTS : requester_id
    ORGANIZATIONS ||--o{ INFORMATION_REQUESTS : organization_id
    INFORMATION_REQUESTS ||--o{ INFORMATION_REQUEST_DOCUMENTS : information_request_id
    INFORMATION_REQUESTS ||--o{ INFORMATION_REQUEST_EVENTS : information_request_id
    USERS ||--o{ INFORMATION_REQUEST_EVENTS : created_by_id
    INFORMATION_REQUESTS |o--o{ DATASETS : information_request_id
```

## Puntos de atención

- `information_requests` es la raíz; documentos y eventos son `CASCADE` ante borrado físico; el pedido tiene soft delete.
- `requester_id` y `organization_id` son `NOT NULL` + `RESTRICT`.
- `status` tiene 9 estados; `legal_basis`, `reference_code`, `public_url` libres; `reference_code` sin UNIQUE (`GAP-032`).
- `information_request_documents.kind` (`request`, `response`, `appeal`, `other`) y `information_request_events.kind` (8 valores) son enums distintos (`GAP-022` no aplica aquí: tienen default/ninguno según tabla).
- `InformationRequest` no declara `events` ni `datasets` (`GAP-007`).
- `InformationRequestDocument` sin `created_by_id` ni `deleted_at` (`GAP-014`).
- `datasets.information_request_id` permite derivar datasets del pedido (relación por FK, no declarada en el modelo).
