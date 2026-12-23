---
id: ENT-article_reaction
type: entity
domain: DOM-journalism
table: TBL-article_reactions
model: MDL-ArticleReaction
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo ArticleReaction)
verified_against_code: false
related: [ENT-article, ENT-user]
---

# ENT-article_reaction — `article_reactions`

**Resumen.** Reacción de un usuario a un artículo (`useful` o `important`), una por tipo.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `article_reactions` (`TBL-article_reactions`) |
| Modelo | `ArticleReaction` (`MDL-ArticleReaction`) |
| Dominio | `DOM-journalism` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `article_id` | foreign_id | No | — | FK → `articles.id` CASCADE ON DELETE |
| `user_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `kind` | enum | No | — | `ENM-article_reactions_kind` |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-article_reactions.article_id` | `article_id` | `TBL-articles.id` | CASCADE | `CON-article_reactions-article_id_user_id_kind` (primero) | No |
| `FK-article_reactions.user_id` | `user_id` | `TBL-users.id` | RESTRICT | `IDX-article_reactions-user_id` | No |

## Relaciones declaradas (`ArticleReaction`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ArticleReaction-article` | `article` | BelongsTo | `MDL-Article` | `article_reactions.article_id` |
| `REL-ArticleReaction-user` | `user` | BelongsTo | `MDL-User` | `article_reactions.user_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-article_reactions-article_id_user_id_kind` — UNIQUE (`article_id`, `user_id`, `kind`)
- `IDX-article_reactions-user_id`

## Enumeraciones

- `ENM-article_reactions_kind`: `useful`, `important` (sin default)

## Vacíos y notas

- `GAP-005` — `Article` no declara `reactions`.
- `GAP-001` — `User` no declara `article_reactions`.
- `[inferred]` El UNIQUE (`article_id`, `user_id`, `kind`) permite a un mismo usuario reaccionar con `useful` y con `important` en el mismo artículo.
- `[inferred]` Sin soft delete: `article_id` `CASCADE` solo actúa ante borrado físico de un artículo; con soft delete las reacciones persisten.
