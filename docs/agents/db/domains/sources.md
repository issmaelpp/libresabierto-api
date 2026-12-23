---
id: DOM-sources
type: domain
tables: [sources, article_source]
status: derived
updated: 2026-12-18
---

# `DOM-sources` — Fuentes documentales

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `sources` | `ENT-source` | `Source` | `MIG-2026_12_15_000003` + `MIG-2026_12_15_000004` | `db/entities/sources/sources.md` |
| `article_source` | `ENT-article_source` | `ArticleSource` | `MIG-2026_12_15_000003` | `db/entities/sources/article_source.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ SOURCES : created_by_id
    ORGANIZATIONS |o--o{ SOURCES : organization_id
    SOURCES ||--o{ ARTICLE_SOURCE : source_id
    ARTICLES ||--o{ ARTICLE_SOURCE : article_id
    SOURCES ||--o{ CLAIM_SOURCE : source_id
```

## Puntos de atención

- `sources` tiene soft delete; `article_source` no.
- `article_source` es pivote con atributo `note` y modelo propio (`ArticleSource`).
- `sources.kind` es enum sin default (`GAP-022`).
- `sources` puede referenciar `organization` (nullable, `SET NULL`) y ser referenciada por `claim_source.source_id` (`RESTRICT`).
- `Source` no declara `claim_sources` (`GAP-011`).

## Flujo

Fuente creada por usuario → asociada a artículos con nota → citada como evidencia de claims (`ENT-claim_source`).
