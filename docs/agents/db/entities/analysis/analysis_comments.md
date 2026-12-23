---
id: ENT-analysis_comment
type: entity
domain: DOM-analysis
table: TBL-analysis_comments
model: MDL-AnalysisComment
migration: MIG-2026_12_15_000007
status: declared
sources:
  - database/migrations/2026_12_15_000007_create_analysis_tables.rs
  - src/models (Modelo AnalysisComment)
verified_against_code: false
related: [ENT-analysis, ENT-user]
---

# ENT-analysis_comment — `analysis_comments`

**Resumen.** Comentario jerárquico de un usuario sobre un análisis, con ocultamiento y soft delete.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `analysis_comments` (`TBL-analysis_comments`) |
| Modelo | `AnalysisComment` (`MDL-AnalysisComment`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000007` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `analysis_id` | foreign_id | No | — | FK → `analyses.id` CASCADE ON DELETE |
| `user_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `parent_id` | foreign_id | Sí | — | FK → `analysis_comments.id` CASCADE ON DELETE |
| `body` | text | No | — | |
| `hidden_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-analysis_comments.analysis_id` | `analysis_id` | `TBL-analyses.id` | CASCADE | `IDX-analysis_comments-analysis_id_created_at` | No |
| `FK-analysis_comments.user_id` | `user_id` | `TBL-users.id` | RESTRICT | INDEX en columna (`GAP-035`) | No |
| `FK-analysis_comments.parent_id` | `parent_id` | `TBL-analysis_comments.id` | CASCADE | Sin índice explícito | Sí |

## Relaciones declaradas (`AnalysisComment`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-AnalysisComment-analysis` | `analysis` | BelongsTo | `MDL-Analysis` | `analysis_comments.analysis_id` |
| `REL-AnalysisComment-user` | `user` | BelongsTo | `MDL-User` | `analysis_comments.user_id` |
| `REL-AnalysisComment-parent` | `parent` | BelongsTo, opcional | `MDL-AnalysisComment` | `analysis_comments.parent_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-analysis_comment` | `FK-analysis_comments.parent_id` | CASCADE | **No** (no declara `children`) → `GAP-009` |

## Restricciones e índices

- `IDX-analysis_comments-analysis_id_created_at` — (`analysis_id`, `created_at`)
- INDEX de columna en `user_id` (`GAP-035`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-009` — `AnalysisComment` no declara `children`.
- `GAP-001` — `User` no declara `analysis_comments`.
- `GAP-030` — `CASCADE` con soft delete de `analyses` y de los propios comentarios.
- `[inferred]` A diferencia de `article_comments`, no hay índice explícito en `parent_id` (solo `analysis_id, created_at`).
- `[inferred]` `parent_id` autorreferencial `CASCADE`: borrar físicamente un comentario raíz borra la rama completa.
