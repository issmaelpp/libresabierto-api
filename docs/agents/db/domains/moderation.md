---
id: DOM-moderation
type: domain
tables: [reports, moderation_actions]
status: derived
updated: 2026-12-18
---

# `DOM-moderation` — Moderación

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `reports` | `ENT-report` | `Report` | `MIG-2026_12_15_000008` | `db/entities/moderation/reports.md` |
| `moderation_actions` | `ENT-moderation_action` | `ModerationAction` | `MIG-2026_12_15_000008` | `db/entities/moderation/moderation_actions.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ REPORTS : reporter_id
    USERS |o--o{ REPORTS : resolved_by_id
    USERS ||--o{ MODERATION_ACTIONS : moderator_id
    REPORTS |o--o{ MODERATION_ACTIONS : report_id
```

## Puntos de atención

- Ambas tablas usan `target_type` + `target_id` sin FK (`GAP-016`). Ver `db/relations/polymorphic.md`.
- `reports` tiene UNIQUE (`reporter_id`, `target_type`, `target_id`): un usuario no puede volver a reportar el mismo objetivo tras resolverse (`GAP-021`).
- Ninguna tiene soft delete (`GAP-024`).
- `Report` no declara `actions` (`GAP-012`).
- `moderation_actions.report_id` nullable, `SET NULL`: se pueden registrar acciones sin reporte o perder el vínculo si el reporte se borra físicamente.
- `action_type` incluye `dismiss_report`, que solapa con `reports.status = dismissed` (`inferred`).
- `resolved_by_id`/`resolved_at` viven en `reports`; `moderator_id`/`action_type` en `moderation_actions`.
