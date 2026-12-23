---
id: GAPS-contradictions
type: reference
status: derived
updated: 2026-12-23
---

# Contradicciones e inconsistencias (`GAP-016` … `GAP-027`)

Diferencias internas o entre tablas dentro de las fuentes. No son necesariamente errores; algunas son decisiones de diseño no explicadas.

## `GAP-016` — `reports`/`moderation_actions` sin `morph`

`target_type` (enum) + `target_id` (bigint) apuntan a 7 entidades distintas. No hay relación `morphTo` declarada, no hay FK y no hay garantía de que el objetivo exista. Mapeo en `db/relations/polymorphic.md`.

## `GAP-017` — `reputation_events` sin `morph`

`reference_type` es `string` (no enum) y `reference_id` bigint. Peor caso que `GAP-016`: ni siquiera los valores posibles están documentados. No hay relación `morphTo`.

## `GAP-018` — `categories.slug` doble UNIQUE

`categories.slug` tiene UNIQUE de columna (`CON-categories-slug`) **y** UNIQUE parcial `WHERE deleted_at IS NULL` (`CON-categories_slug_active_unique`).

- Efecto: el UNIQUE de columna cubre también las filas con `deleted_at` no nulo → el slug de una categoría borrada lógicamente **no** puede reutilizarse.
- Es la única de las 7 entidades con slug que hace esto. `zones`, `organizations`, `articles`, `datasets`, `surveys`, `analyses` usan solo el parcial.
- Puede ser intencional (conservar slugs históricos) o un residuo; verificar en la migración.

## `GAP-019` — `users.username` `NOT NULL` en `ALTER`

`MIG-2026_12_15_000001` agrega `username string NOT NULL` sin default a una tabla existente desde `MIG-0001_01_01_000000`. Si hay filas, la migración falla en PostgreSQL salvo que la tabla esté vacía o se haga en pasos. Verificar el `.rs` (puede haber default no documentado en la fuente).

## `GAP-020` — Política `ON DELETE` sobre `users` inconsistente

`survey_submissions.user_id` y `api_tokens.user_id` son `CASCADE`; las demás FKs hacia `users` son `RESTRICT` o `NULL`:

| FK a `users` | ON DELETE |
|---|---|
| `survey_submissions.user_id`, `api_tokens.user_id` | CASCADE |
| `media.uploader_id`, `articles.author_id`, `article_revisions.editor_id`, `article_comments.user_id`, `article_reactions.user_id`, `sources.created_by_id`, `datasets.owner_id`, `dataset_versions.created_by_id`, `information_requests.requester_id`, `information_request_events.created_by_id`, `surveys.creator_id`, `analyses.author_id`, `analysis_claims.author_id`, `analysis_comments.user_id`, `reports.reporter_id`, `moderation_actions.moderator_id`, `claim_reviews.user_id`, `reputation_events.user_id` | RESTRICT |
| `articles.editor_id`, `reports.resolved_by_id` | NULL |

Efecto `[inferred]`: borrar físicamente un usuario elimina sus submissions de encuesta y respuestas asociadas (`survey_answers.submission_id` CASCADE) y sus tokens de API; si existe cualquier fila que lo referencie por una de las FKs `RESTRICT`, el borrado falla. Con soft delete no ocurre ninguna de las dos cosas.

## `GAP-021` — `reports` no permite re-reportar

UNIQUE (`reporter_id`, `target_type`, `target_id`) es global, no filtrado por `status`. Tras `resolved`/`dismissed`, el mismo usuario no puede volver a reportar el mismo objetivo. Verificar si hay borrado físico o lógica de reapertura.

## `GAP-022` — `sources.kind` sin default

Es el único enum `NOT NULL` de dominio sin default en la fuente (`articles.kind` default `news`, etc.). Un `INSERT` sin `kind` falla, a diferencia del resto.

## `GAP-023` — Patrón N:M dual

- `Article.tags` / `Tag.articles` / `Dataset.tags` / `Tag.datasets` usan `BelongsToMany`.
- `Article.sources`, `Analysis.dataset_versions`, `Analysis.surveys`, `AnalysisClaim.sources`, `AnalysisClaim.reviews` usan `HasMany` sobre un modelo pivote.
- `article_source`, `claim_source`, `claim_reviews` tienen atributos propios que justifican patrón B; `analysis_dataset_versions` y `analysis_surveys` **no tienen atributos** y aun así usan patrón B.

Implicación: no se puede asumir `BelongsToMany` uniformemente. Ver `db/relations/pivots.md`.

## `GAP-024` — `reports`/`moderation_actions` sin soft delete

Frente al resto de entidades de dominio (usuario, artículos, datasets, pedidos, encuestas, análisis, claims), las dos tablas de moderación no tienen `deleted_at`. Una acción de moderación no puede revertirse sin borrado físico. Además `moderation_actions.report_id` es `SET NULL`, por lo que borrar un reporte desvincula sus acciones.

## `GAP-025` — `analyses.status` incluye `open`

`ENM-analyses_status` = `draft`, `open`, `published`, `archived`. Ni `articles` ni `datasets` ni `surveys` usan `open` con el mismo sentido (`surveys.status` también tiene `open`). El significado de `open` en un análisis no está documentado.

## `GAP-026` — `sessions.user_id` sin FK

Columna `big_integer` indexada sin FK a `users`. No se garantiza integridad ni efecto de borrado. Tabla potencialmente gestionada por el framework de sesiones.

## `GAP-027` — `job_batch_jobs` sin FKs

`batch_id` y `job_id` no tienen FK hacia `job_batches.id` ni `jobs.id`, y no hay índice explícito sobre `job_id`. Tabla de framework; puede ser intencional por rendimiento.
