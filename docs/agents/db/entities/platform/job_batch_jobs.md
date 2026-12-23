---
id: ENT-job_batch_job
type: framework-table
domain: DOM-platform
table: TBL-job_batch_jobs
model: none
migration: MIG-0001_01_01_000002
status: declared
sources:
  - database/migrations/0001_01_01_000002_create_jobs_table.rs (macro laravel::queue::tables!())
verified_against_code: false
related: [ENT-job_batch, ENT-job]
---

# ENT-job_batch_job — `job_batch_jobs`

**Resumen.** Pertenencia de un trabajo a un lote, con estado. PK compuesta (`batch_id`, `job_id`). Sin modelo ni FKs declaradas.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `job_batch_jobs` (`TBL-job_batch_jobs`) |
| Modelo | ninguno |
| Dominio | `DOM-platform` |
| Migración | `MIG-0001_01_01_000002` (`laravel::queue::tables!()`) |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `batch_id` | string(36) | No | — | PK compuesta (`batch_id`, `job_id`) |
| `job_id` | string(36) | No | — | PK compuesta (`batch_id`, `job_id`) |
| `status` | string(16) | No | — | |

## Claves foráneas

Ninguna (`GAP-027`).

## Relaciones declaradas

Ninguna. No hay modelo.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- PRIMARY KEY (`batch_id`, `job_id`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-027` — sin FKs hacia `job_batches.id` ni `jobs.id`; sin índice explícito sobre `job_id`.
- `GAP-033` — columnas de la migración estándar del framework, no verificadas.
- `[inferred]` `status` es string(16) sin enum; valores no documentados.
