---
id: ENT-session
type: framework-table
domain: DOM-identity
table: TBL-sessions
model: none
migration: MIG-0001_01_01_000000
status: declared
sources:
  - database/migrations/0001_01_01_000000_create_users_table.rs
verified_against_code: false
related: [ENT-user]
---

# ENT-session — `sessions`

**Resumen.** Sesiones de usuario del framework. Sin modelo ni relaciones declaradas.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `sessions` (`TBL-sessions`) |
| Modelo | ninguno |
| Dominio | `DOM-identity` |
| Migración | `MIG-0001_01_01_000000` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | string | No | — | PRIMARY KEY |
| `user_id` | big_integer | Sí | — | INDEX |
| `ip_address` | string(45) | Sí | — | |
| `user_agent` | text | Sí | — | |
| `payload` | long_text | No | — | |
| `last_activity` | timestamp | No | — | INDEX |

## Claves foráneas

Ninguna. `user_id` es un `big_integer` indexado sin FK declarada.

## Relaciones declaradas

Ninguna.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- PRIMARY KEY (`id`)
- `IDX-sessions-user_id`
- `IDX-sessions-last_activity`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-026` — `sessions.user_id` no tiene FK hacia `users`; no se garantiza integridad referencial ni comportamiento de borrado.
- `[inferred]` Tabla de framework; probablemente gestionada por el ciclo de sesiones de Laravel for Rust, no por acciones de dominio.
