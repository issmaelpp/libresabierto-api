---
id: GAPS-ambiguities
type: reference
status: derived
updated: 2026-12-18
---

# Ambigüedades y vacíos de información (`GAP-028` … `GAP-035`)

Lo que las fuentes no permiten determinar. No inventar; verificar en código.

## `GAP-028` — Nulabilidad de `created_at` / `updated_at`

La nota general de las fuentes dice que `timestamps()` agrega `created_at` y `updated_at` "(timestamp, nullable según el esquema del framework)", mientras las tablas los marcan como `Sí` (nullables). No se puede confirmar si son `NOT NULL` con default o nullables en `laravel-rust`. Asumir nullable al insertar; no asumir `NOT NULL` al escribir validaciones.

## `GAP-029` — Tipo exacto de `id()` y `foreign_id()`

La nota dice que `id()` crea "clave primaria autoincremental (bigint)" y que `foreign_id("x")` crea "columna bigint". En las tablas las columnas FK figuran como `foreign_id`, no `big_integer`. Se documentó `big_integer`/`id (PK)` como tipo derivado. No hay tipos `unsigned`/`serial` explícitos en la fuente.

## `GAP-030` — Soft delete frente a FKs

14 tablas tienen `deleted_at`: `users`, `zones`, `media`, `categories`, `articles`, `article_comments`, `sources`, `organizations`, `datasets`, `information_requests`, `surveys`, `analyses`, `analysis_claims`, `analysis_comments`.

En PostgreSQL, un `UPDATE ... SET deleted_at = now()` **no dispara** `ON DELETE CASCADE`, `RESTRICT` ni `SET NULL`. Consecuencias recurrentes documentadas en las fichas:

- Hijos con `CASCADE` no se eliminan al borrar lógicamente al padre (p. ej. `article_revisions`, `survey_questions`, `survey_submissions`).
- Referencias `RESTRICT` no bloquean el borrado lógico (p. ej. `users` con `articles.author_id = RESTRICT` puede marcarse `deleted_at`).
- Referencias `NULL ON DELETE` conservan el ID del padre borrado lógicamente (p. ej. `datasets.license_id`).
- No se documenta si la aplicación purga o filtra por `deleted_at` en cascada. Verificar acciones/observadores.

## `GAP-031` — Orden interno de migraciones y mapeo modelo→tabla

- No se conoce el orden exacto de creación de tablas **dentro** de una misma migración (p. ej. `organizations` antes que `datasets` en `MIG-2026_12_15_000004`; `zones` antes de alterar `users` en `MIG-2026_12_15_000001`). Se asumió dependencias lógicas.
- El mapeo modelo→tabla se derivó por convención plural snake_case. Coincide en los 35 casos documentados, pero no se verificó en `src/models/`.
- No se verificaron los archivos `.rs` reales: las columnas y archivos provienen de la documentación previa.

## `GAP-032` — Invariantes de columnas opcionales

No hay CHECK que garantice:

- `sources`: al menos uno de `url`, `archived_url`, `storage_path`.
- `dataset_resources`: al menos uno de `storage_path`, `download_url`.
- `information_requests.reference_code`: unicidad ni formato.
- `analyses`/`datasets`/`articles`: coherencia entre `status`, `published_at` y `hidden_at`.
- `survey_answers`: al menos un `value_*` presente (actualmente todos opcionales).
- `dataset_versions.version_label`: formato.
- `reputation_events.points`: signo o rango.
- `users.reputation_points` vs suma de `reputation_events`: no hay trigger documentado.
- URLs: formato no validado en base.

Si la aplicación depende de alguno, debe hacerlo cumplir en validación/acciones.

## `GAP-033` — Tablas de framework no verificadas

`cache`, `cache_locks`, `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` provienen de macros (`laravel::cache::tables!()`, `laravel::queue::tables!()`). Las columnas se tomaron de "la migración estándar del framework" según la fuente; no se verificaron contra `laravel-rust`. No crear lógica de dominio sobre estas tablas.

## `GAP-034` — Índices sin nombre

Las fuentes listan índices al final de cada tabla sin nombre (`(status, published_at)`). Se les asignó `IDX-<tabla>-<cols>` como identificador derivado. Si se genera una migración que los nombra, usar el nombre real de la base (consultar `\d <tabla>` en PostgreSQL).

## `GAP-035` — INDEX en columna vs bloque de índices

Las fuentes marcan columnas con la etiqueta INDEX en la fila de la columna y además listan índices al final de la tabla. No siempre coinciden: p. ej. `articles.editor_id` y `articles.cover_media_id` dicen INDEX en la columna pero no figuran en el bloque final; `sources.created_by_id`, `datasets.owner_id`, `surveys.creator_id`, `analyses.author_id` y otros casos iguales.

Se documentan ambos:

- Si existe bloque `INDEX (...)`, se indexó como `IDX-...`.
- Si solo hay INDEX en la columna, se anotó "INDEX en columna (`GAP-035`)" en `fk-graph.md` y en la ficha; `constraints.md` le asigna igualmente un `IDX-<tabla>-<columna>` derivado para tener un catálogo único de índices.

No se sabe si son índices individuales reales o una forma abreviada de la fuente. Verificar con `\d` antes de asumir su existencia.
