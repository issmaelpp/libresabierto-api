---
id: DOM-platform
type: domain
tables: [cache, cache_locks, jobs, failed_jobs, job_batches, job_batch_jobs]
status: derived
updated: 2026-12-18
---

# `DOM-platform` — Infraestructura

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `cache` | `ENT-cache` | — | `MIG-0001_01_01_000001` | `db/entities/platform/cache.md` |
| `cache_locks` | `ENT-cache_lock` | — | `MIG-0001_01_01_000001` | `db/entities/platform/cache_locks.md` |
| `jobs` | `ENT-job` | — | `MIG-0001_01_01_000002` | `db/entities/platform/jobs.md` |
| `failed_jobs` | `ENT-failed_job` | — | `MIG-0001_01_01_000002` | `db/entities/platform/failed_jobs.md` |
| `job_batches` | `ENT-job_batch` | — | `MIG-0001_01_01_000002` | `db/entities/platform/job_batches.md` |
| `job_batch_jobs` | `ENT-job_batch_job` | — | `MIG-0001_01_01_000002` | `db/entities/platform/job_batch_jobs.md` |

## Diagrama ER

```mermaid
erDiagram
    JOB_BATCHES ||..o{ JOB_BATCH_JOBS : "sin FK (GAP-027)"
    JOBS ||..o{ JOB_BATCH_JOBS : "sin FK (GAP-027)"
```

> Las líneas punteadas indican relación lógica **sin** FK.

## Puntos de atención

- Creadas por macros: `laravel::cache::tables!()` y `laravel::queue::tables!()`.
- Sin modelos, sin soft delete, sin FKs.
- Columnas tomadas de la migración estándar del framework, no verificadas (`GAP-033`).
- `job_batch_jobs` tiene PK compuesta (`batch_id`, `job_id`) y `status` string(16).
- `job_batches.failed_jobs` es una columna contadora, no la tabla `failed_jobs`.
- No modificar estas tablas con migraciones manuales salvo que se reemplace el macro (`inferred`).
