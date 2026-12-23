---
id: ENT-api_token
type: entity
domain: DOM-identity
table: TBL-api_tokens
model: MDL-ApiToken
migration: MIG-2026_12_15_000010
status: declared
sources:
  - database/migrations/2026_12_15_000010_create_api_tokens.rs
  - src/models (Modelo ApiToken)
verified_against_code: false
related: [ENT-user]
---

# ENT-api_token — `api_tokens`

**Resumen.** Token personal de API asociado a un usuario, con fecha de expiración y revocación opcional.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `api_tokens` (`TBL-api_tokens`) |
| Modelo | `ApiToken` (`MDL-ApiToken`) |
| Dominio | `DOM-identity` |
| Migración | `MIG-2026_12_15_000010` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `user_id` | foreign_id | No | — | FK → `users.id` CASCADE ON DELETE |
| `expires_at` | timestamp | No | — | INDEX |
| `revoked_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-api_tokens.user_id` | `user_id` | `TBL-users.id` | CASCADE | `IDX-api_tokens-user_id_revoked_at` (primero) | No |

## Relaciones declaradas (`ApiToken`)

Ninguna. El modelo `ApiToken` solo declara columnas; el acceso al usuario no se modela con `BelongsTo`.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `IDX-api_tokens-user_id_revoked_at` — (`user_id`, `revoked_at`)
- `IDX-api_tokens-expires_at` — (`expires_at`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-001` — `users` no declara una relación inversa hacia `api_tokens`.
- `GAP-020` — `api_tokens.user_id` es `CASCADE`, otra excepción a la política general de FKs hacia `users`; `api_tokens` no tiene soft delete.
- `[inferred]` `revoked_at` marca tokens revocados sin borrarlos; la fuente no impone un CHECK que relacione `revoked_at` con `expires_at`.
- La fuente no declara columnas para el secreto del token ni para un nombre/descripción.
