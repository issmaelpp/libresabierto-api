---
id: DB-relations-polymorphic
type: reference
status: derived
updated: 2026-12-18
---

# Referencias polimórficas

Tres tablas apuntan a entidades por par de columnas (`*_type`, `*_id`) sin relación `morph` declarada en los modelos (`GAP-016`, `GAP-017`).

| Tabla | ENT | Columnas | Tipo de `type` | `ON DELETE` | FKs reales |
|---|---|---|---|---|---|
| `reports` | `ENT-report` | `target_type`, `target_id` | `ENM-reports_target_type` (enum) | — | ninguna sobre el objetivo |
| `moderation_actions` | `ENT-moderation_action` | `target_type`, `target_id` | `ENM-moderation_actions_target_type` (enum) | — | ninguna sobre el objetivo |
| `reputation_events` | `ENT-reputation_event` | `reference_type`, `reference_id` | `string` libre | — | ninguna sobre el objetivo |

## Mapeo de `target_type` a entidades

Válido para `reports` y `moderation_actions` (mismos 7 valores):

| Valor de `target_type` | Entidad | Tabla | Ficha |
|---|---|---|---|
| `article` | `ENT-article` | `articles` | `db/entities/journalism/articles.md` |
| `article_comment` | `ENT-article_comment` | `article_comments` | `db/entities/journalism/article_comments.md` |
| `analysis` | `ENT-analysis` | `analyses` | `db/entities/analysis/analyses.md` |
| `analysis_comment` | `ENT-analysis_comment` | `analysis_comments` | `db/entities/analysis/analysis_comments.md` |
| `analysis_claim` | `ENT-analysis_claim` | `analysis_claims` | `db/entities/analysis/analysis_claims.md` |
| `dataset` | `ENT-dataset` | `datasets` | `db/entities/open-data/datasets.md` |
| `user` | `ENT-user` | `users` | `db/entities/identity/users.md` |

El mapeo es `derived` por nombre; la fuente no declara la resolución.

## Implicaciones

- No hay integridad referencial: borrar el objetivo deja reportes/acciones/eventos huérfanos.
- `target_id` es `big_integer`, por lo que apunta a `id` bigint autoincremental (excepto `sessions`/`job_batches` que usan string, pero no son objetivos válidos).
- `reputation_events.reference_type` no tiene enum ni documentación de valores. **No asumas valores**; verificar en código.
- No hay `morphTo`/`morphMany` declarado; si se agrega, requiere `GAP-016`/`GAP-017` verificados antes.

## Consulta

- Reportes de un artículo: `reports WHERE target_type = 'article' AND target_id = ?`.
- Acciones sobre un claim: `moderation_actions WHERE target_type = 'analysis_claim' AND target_id = ?`.
- Para un conteo fiable por tipo conviene filtrar también `status` (`reports`) o `action_type` (`moderation_actions`).
