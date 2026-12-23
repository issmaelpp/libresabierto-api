---
id: ENT-failed_job
type: framework-table
domain: DOM-platform
table: TBL-failed_jobs
model: none
migration: MIG-0001_01_01_000002
status: declared
sources:
  - database/migrations/0001_01_01_000002_create_jobs_table.rs (macro laravel::queue::tables!())
verified_against_code: false
related: [ENT-job]
---

# ENT-failed_job — `failed_jobs`

**Resumen.** Registro de trabajos fallidos del framework, con UUID `job_id` único y error. Sin modelo de dominio.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `failed_jobs` (`TBL-failed_jobs`) |
| Modelo | ninguno |
| Dominio | `DOM-platform` |
| Migración | `MIG-0001_01_01_000002` (`laravel::queue::tables!()`) |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `job_id` | string(36) | No | — | UNIQUE (`CON-failed_jobs-job_id`) |
| `connection` | string | No | — | |
| `queue` | string | No | — | |
| `payload` | long_text | No | — | |
| `error` | long_text | No | — | |
| `failed_at` | timestamp | No | — | |

## Claves foráneas

Ninguna.

## Relaciones declaradas

Ninguna. No hay modelo.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- PRIMARY KEY (`id`)
- `CON-failed_jobs-job_id` — UNIQUE (`job_id`)
- `IDX-failed_jobs-connection_queue_failed_at` — (`connection`, `queue`, `failed_at`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-033` — columnas de la migración estándar del framework, no verificadas.
- `[inferred]` `failed_jobs.failed_jobs` no existe: la tabla `failed_jobs` y la columna `job_batches.failed_jobs` son cosas distintas.
