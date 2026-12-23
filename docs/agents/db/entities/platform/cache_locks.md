---
id: ENT-cache_lock
type: framework-table
domain: DOM-platform
table: TBL-cache_locks
model: none
migration: MIG-0001_01_01_000001
status: declared
sources:
  - database/migrations/0001_01_01_000001_create_cache_table.rs (macro laravel::cache::tables!())
verified_against_code: false
related: []
---

# ENT-cache_lock — `cache_locks`

**Resumen.** Tabla de bloqueos de caché del framework. Sin modelo de dominio ni relaciones.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `cache_locks` (`TBL-cache_locks`) |
| Modelo | ninguno |
| Dominio | `DOM-platform` |
| Migración | `MIG-0001_01_01_000001` (`laravel::cache::tables!()`) |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `key` | string | No | — | PRIMARY KEY |
| `owner` | string | No | — | |
| `expiration` | timestamp | No | — | INDEX (`IDX-cache_locks-expiration`) |

## Claves foráneas

Ninguna.

## Relaciones declaradas

Ninguna. No hay modelo.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- PRIMARY KEY (`key`)
- `IDX-cache_locks-expiration` — (`expiration`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-033` — columnas de la migración estándar del framework, no verificadas.
