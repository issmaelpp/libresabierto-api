---
id: ENT-information_request_document
type: entity
domain: DOM-information-requests
table: TBL-information_request_documents
model: MDL-InformationRequestDocument
migration: MIG-2026_12_15_000005
status: declared
sources:
  - database/migrations/2026_12_15_000005_create_information_requests_tables.rs
  - src/models (Modelo InformationRequestDocument)
verified_against_code: false
related: [ENT-information_request]
---

# ENT-information_request_document — `information_request_documents`

**Resumen.** Documento adjunto a un pedido de información (solicitud, respuesta, apelación u otro), con metadatos de archivo.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `information_request_documents` (`TBL-information_request_documents`) |
| Modelo | `InformationRequestDocument` (`MDL-InformationRequestDocument`) |
| Dominio | `DOM-information-requests` |
| Migración | `MIG-2026_12_15_000005` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `information_request_id` | foreign_id | No | — | FK → `information_requests.id` CASCADE ON DELETE |
| `title` | string | No | — | |
| `storage_path` | string | No | — | |
| `mime_type` | string | Sí | — | |
| `size_bytes` | big_integer | Sí | — | |
| `received_at` | timestamp | Sí | — | |
| `kind` | enum | No | `other` | `ENM-information_request_documents_kind` |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-information_request_documents.information_request_id` | `information_request_id` | `TBL-information_requests.id` | CASCADE | `IDX-information_request_documents-information_request_id_received_at` | No |

## Relaciones declaradas (`InformationRequestDocument`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-InformationRequestDocument-information_request` | `information_request` | BelongsTo | `MDL-InformationRequest` | `information_request_documents.information_request_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-information_request_documents-information_request_id_received_at` — (`information_request_id`, `received_at`)

## Enumeraciones

- `ENM-information_request_documents_kind`: `request`, `response`, `appeal`, `other` (default `other`)

## Vacíos y notas

- `GAP-014` — sin `created_by_id` (no se registra quién adjuntó el documento) y sin `deleted_at` (borrado físico).
- `GAP-030` — `information_request_id` es `CASCADE`; el soft delete del pedido no elimina documentos.
- `[inferred]` `received_at` no se relaciona con `created_at`; no hay restricción de orden.
