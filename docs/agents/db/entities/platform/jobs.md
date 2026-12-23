---
id: ENT-job
type: framework-table
domain: DOM-platform
table: TBL-jobs
model: none
migration: MIG-0001_01_01_000002
status: declared
sources:
  - database/migrations/0001_01_01_000002_create_jobs_table.rs (macro laravel::queue::tables!())
verified_against_code: false
related: [ENT-failed_job, ENT-job_batch, ENT-job_batch_job]
---

# ENT-job — `jobs`

**Resumen.** Cola de trabajos del framework. Sin modelo de dominio ni relaciones declaradas.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `jobs` (`TBL-jobs`) |
| Modelo | ninguno |
| Dominio | `DOM-platform` |
| Migración | `MIG-0001_01_01_000002` (`laravel::queue::tables!()`) |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `queue` | string | No | — | |
| `payload` | long_text | No | — | |
| `attempts` | integer | No | `0` | |
| `reserved_at` | timestamp | Sí | — | |
| `available_at` | timestamp | No | — | |
| `created_at` | timestamp | No | — | |

## Claves foráneas

Ninguna.

## Relaciones declaradas

Ninguna. No hay modelo.

## Relaciones entrantes

Ninguna (`job_batch_jobs.job_id` no declara FK, `GAP-027`).

## Restricciones e índices

- PRIMARY KEY (`id`)
- `IDX-jobs-queue_id` — (`queue`, `id`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-033` — columnas de la migración estándar del framework, no verificadas.
- `GAP-027` — `job_batch_jobs.job_id` no tiene FK hacia `jobs.id`.
