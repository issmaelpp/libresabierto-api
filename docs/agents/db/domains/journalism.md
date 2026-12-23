---
id: DOM-journalism
type: domain
tables: [articles, article_revisions, article_tag, article_comments, article_reactions]
status: derived
updated: 2026-12-18
---

# `DOM-journalism` — Periodismo

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `articles` | `ENT-article` | `Article` | `MIG-2026_12_15_000002` | `db/entities/journalism/articles.md` |
| `article_revisions` | `ENT-article_revision` | `ArticleRevision` | `MIG-2026_12_15_000002` | `db/entities/journalism/article_revisions.md` |
| `article_tag` | `ENT-article_tag` | — (pivote) | `MIG-2026_12_15_000002` | `db/entities/journalism/article_tag.md` |
| `article_comments` | `ENT-article_comment` | `ArticleComment` | `MIG-2026_12_15_000002` | `db/entities/journalism/article_comments.md` |
| `article_reactions` | `ENT-article_reaction` | `ArticleReaction` | `MIG-2026_12_15_000002` | `db/entities/journalism/article_reactions.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ ARTICLES : author_id
    USERS |o--o{ ARTICLES : editor_id
    CATEGORIES |o--o{ ARTICLES : category_id
    MEDIA |o--o{ ARTICLES : cover_media_id
    ARTICLES ||--o{ ARTICLE_REVISIONS : article_id
    USERS ||--o{ ARTICLE_REVISIONS : editor_id
    ARTICLES ||--o{ ARTICLE_COMMENTS : article_id
    USERS ||--o{ ARTICLE_COMMENTS : user_id
    ARTICLE_COMMENTS ||--o{ ARTICLE_COMMENTS : parent_id
    ARTICLES ||--o{ ARTICLE_REACTIONS : article_id
    USERS ||--o{ ARTICLE_REACTIONS : user_id
    ARTICLES }o--o{ TAGS : article_tag
    ARTICLES ||--o{ ARTICLE_SOURCE : article_id
```

## Puntos de atención

- Artículo y sus hijos: revisiones y comentarios (`CASCADE`), reacciones y pivote de etiquetas.
- `articles.editor_id` es opcional (`NULL ON DELETE`).
- `articles.slug` único parcial `WHERE deleted_at IS NULL`.
- `Article.sources` es `HasMany ArticleSource`, no `BelongsToMany` (`GAP-023`).
- `Article` no declara `reactions` (`GAP-005`).
- `ArticleComment` no declara `children` (`GAP-009`).
- `article_revisions` no tiene soft delete; el borrado físico de un artículo arrastra sus revisiones, pero el borrado lógico no (`GAP-030`).
- `reports`/`moderation_actions` apuntan a `article` y `article_comment` vía `target_type` (`GAP-016`).
- Moderación oculta con `hidden_at` en artículos/comentarios sin relación declarada.
