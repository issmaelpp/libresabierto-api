---
id: ENT-job_batch
type: framework-table
domain: DOM-platform
table: TBL-job_batches
model: none
migration: MIG-0001_01_01_000002
status: declared
sources:
  - database/migrations/0001_01_01_000002_create_jobs_table.rs (macro laravel::queue::tables!())
verified_against_code: false
related: [ENT-job, ENT-job_batch_job]
---

# ENT-job_batch — `job_batches`

**Resumen.** Lote de trabajos en cola del framework, identificado por UUID string(36). Sin modelo de dominio.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `job_batches` (`TBL-job_batches`) |
| Modelo | ninguno |
| Dominio | `DOM-platform` |
| Migración | `MIG-0001_01_01_000002` (`laravel::queue::tables!()`) |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | string(36) | No | — | PRIMARY KEY |
| `name` | string | Sí | — | |
| `total_jobs` | integer | No | — | |
| `pending_jobs` | integer | No | — | |
| `failed_jobs` | integer | No | — | |
| `options` | long_text | No | — | |
| `created_at` | timestamp | No | — | |
| `cancelled_at` | timestamp | Sí | — | |
| `finished_at` | timestamp | Sí | — | |

## Claves foráneas

Ninguna.

## Relaciones declaradas

Ninguna. No hay modelo.

## Relaciones entrantes

Ninguna (`job_batch_jobs.batch_id` no declara FK, `GAP-027`).

## Restricciones e índices

- PRIMARY KEY (`id`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-033` — columnas de la migración estándar del framework, no verificadas.
- `GAP-027` — `job_batch_jobs.batch_id` no tiene FK hacia `job_batches.id`.
- `[inferred]` `failed_jobs` aquí es una columna contadora, no una FK a la tabla `failed_jobs`.
