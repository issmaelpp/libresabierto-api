---
id: DOM-identity
type: domain
tables: [users, api_tokens, sessions, zones]
status: derived
updated: 2026-12-23
---

# `DOM-identity` — Identidad y territorio

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `users` | `ENT-user` | `User` | `MIG-0001_01_01_000000` + `MIG-2026_12_15_000001` | `db/entities/identity/users.md` |
| `sessions` | `ENT-session` | — | `MIG-0001_01_01_000000` | `db/entities/identity/sessions.md` |
| `zones` | `ENT-zone` | `Zone` | `MIG-2026_12_15_000001` | `db/entities/identity/zones.md` |
| `api_tokens` | `ENT-api_token` | `ApiToken` | `MIG-2026_12_15_000010` | `db/entities/identity/api_tokens.md` |

## Diagrama ER

```mermaid
erDiagram
    ZONES ||--o{ ZONES : parent_id
    ZONES |o--o{ USERS : zone_id
    USERS ||--o{ SESSIONS : user_id
    USERS ||--o{ API_TOKENS : user_id
```

## Puntos de atención

- `users` es la entidad más referenciada: 22 FKs entrantes (más `sessions.user_id`, sin FK = 23 columnas relacionadas), de las que `User` solo declara 7 inversas sobre FKs entrantes (`articles`, `datasets`, `surveys`, `survey_submissions`, `analyses`, `reputation_events`, `reports`) más `zone` (`GAP-001`).
- `api_tokens.user_id` es `CASCADE`: borrar físicamente un usuario elimina sus tokens (`GAP-020`).
- `zones` es jerárquica (`parent_id`) y la referencian 5 tablas de otros dominios; `Zone` solo declara `users`, `parent`, `children` (`GAP-003`).
- `users` tiene `zone_id` opcional (`NULL ON DELETE`).
- `users` role enum: `citizen` default.
- `sessions.user_id` no es FK (`GAP-026`); `sessions` no tiene `deleted_at`.
- `zones.slug` único parcial; `users` usa `email` y `username` UNIQUE de columna.

## Dominio vecino

`zones` se referencia desde `datasets`, `surveys`, `analyses`, `survey_answers`; `users` desde casi todos los dominios.
