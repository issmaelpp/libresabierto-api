---
id: ENT-cache
type: framework-table
domain: DOM-platform
table: TBL-cache
model: none
migration: MIG-0001_01_01_000001
status: declared
sources:
  - database/migrations/0001_01_01_000001_create_cache_table.rs (macro laravel::cache::tables!())
verified_against_code: false
related: []
---

# ENT-cache — `cache`

**Resumen.** Tabla de caché del framework. Sin modelo de dominio ni relaciones.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `cache` (`TBL-cache`) |
| Modelo | ninguno |
| Dominio | `DOM-platform` |
| Migración | `MIG-0001_01_01_000001` (`laravel::cache::tables!()`) |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `key` | string | No | — | PRIMARY KEY |
| `value` | medium_text | No | — | |
| `expiration` | timestamp | No | — | INDEX (`IDX-cache-expiration`) |

## Claves foráneas

Ninguna.

## Relaciones declaradas

Ninguna. No hay modelo.

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- PRIMARY KEY (`key`)
- `IDX-cache-expiration` — (`expiration`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-033` — columnas tomadas de la migración estándar del framework; no verificadas contra `laravel-rust`.
- `[inferred]` No modificar con migraciones manuales; usar el macro.
