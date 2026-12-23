---
id: DOM-reputation
type: domain
tables: [reputation_events]
status: derived
updated: 2026-12-18
---

# `DOM-reputation` — Reputación

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `reputation_events` | `ENT-reputation_event` | `ReputationEvent` | `MIG-2026_12_15_000009` | `db/entities/reputation/reputation_events.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ REPUTATION_EVENTS : user_id
    REPUTATION_EVENTS }o--|| ACCOUNT_TARGET_UNKNOWN : "reference_type + reference_id"
```

> El segundo vínculo es lógico (sin FK): `reference_type` es string libre (`GAP-017`).

## Puntos de atención

- Solo `created_at` con default `use_current()`; sin `updated_at`, sin `deleted_at`.
- `points` integer sin CHECK (admite negativos).
- `reason` enum de 7 valores sin default; `claim_confirmed`, `report_upheld` y `*_published` sugieren eventos disparados por otros dominios.
- `users.reputation_points` es el acumulado; no hay trigger documentado que lo sincronice.
- `reference_type`/`reference_id` sin relation `morphTo` (`GAP-017`); no hay índice sobre (`reference_type`, `reference_id`).
- `user_id` RESTRICT impide borrado físico del usuario.
