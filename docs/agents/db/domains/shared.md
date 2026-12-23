---
id: DOM-shared
type: domain
tables: [organizations, licenses, categories, tags, media]
status: derived
updated: 2026-12-18
---

# `DOM-shared` — Catálogos compartidos

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `organizations` | `ENT-organization` | `Organization` | `MIG-2026_12_15_000004` | `db/entities/shared/organizations.md` |
| `licenses` | `ENT-license` | `License` | `MIG-2026_12_15_000004` | `db/entities/shared/licenses.md` |
| `categories` | `ENT-category` | `Category` | `MIG-2026_12_15_000002` | `db/entities/shared/categories.md` |
| `tags` | `ENT-tag` | `Tag` | `MIG-2026_12_15_000002` | `db/entities/shared/tags.md` |
| `media` | `ENT-media` | `Media` | `MIG-2026_12_15_000002` | `db/entities/shared/media.md` |

## Diagrama ER

```mermaid
erDiagram
    ORGANIZATIONS ||--o{ ORGANIZATIONS : parent_id
    ORGANIZATIONS |o--o{ SOURCES : organization_id
    ORGANIZATIONS |o--o{ DATASETS : organization_id
    ORGANIZATIONS ||--o{ INFORMATION_REQUESTS : organization_id
    LICENSES |o--o{ DATASETS : license_id
    CATEGORIES |o--o{ ARTICLES : category_id
    CATEGORIES |o--o{ DATASETS : category_id
    USERS ||--o{ MEDIA : uploader_id
    ARTICLES |o--o{ MEDIA : cover_media_id
    ARTICLES }o--o{ TAGS : article_tag
    DATASETS }o--o{ TAGS : dataset_tag
```

## Puntos de atención

- `categories` y `organizations` son catálogos con `slug` pero con reglas distintas: `categories.slug` tiene UNIQUE de columna + parcial (`GAP-018`), `organizations.slug` solo parcial.
- `tags` no tiene UNIQUE de `slug` ni soft delete (`GAP-013`).
- `media` es usado como portada por `articles.cover_media_id`; `Media` no declara `articles` (`GAP-004`).
- `Organization` no declara `sources`, `information_requests` ni `children` (`GAP-006`).
- `Category` no declara `datasets` (`GAP-002`).
