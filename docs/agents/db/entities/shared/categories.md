---
id: ENT-category
type: entity
domain: DOM-shared
table: TBL-categories
model: MDL-Category
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo Category)
verified_against_code: false
related: [ENT-article, ENT-dataset]
---

# ENT-category — `categories`

**Resumen.** Categoría temática compartida por artículos y datasets. Tiene soft delete.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `categories` (`TBL-categories`) |
| Modelo | `Category` (`MDL-Category`) |
| Dominio | `DOM-shared` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `name` | string | No | — | |
| `slug` | string | No | — | UNIQUE de columna (`CON-categories-slug`) **y** UNIQUE parcial `CON-categories_slug_active_unique` WHERE `deleted_at IS NULL` |
| `description` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

Ninguna saliente.

## Relaciones declaradas (`Category`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Category-articles` | `articles` | HasMany | `MDL-Article` | `articles.category_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-article` | `FK-articles.category_id` | NULL | Sí (`REL-Category-articles`) |
| `ENT-dataset` | `FK-datasets.category_id` | NULL | **No** → `GAP-002` |

## Restricciones e índices

- `CON-categories-slug` — UNIQUE (`slug`)
- `CON-categories_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-002` — `Category` no declara `datasets` pese a `datasets.category_id`.
- `GAP-018` — única tabla con UNIQUE de columna y UNIQUE parcial simultáneos sobre el mismo `slug`: el índice de columna anula el beneficio del parcial (no se puede reutilizar el slug de una categoría borrada). Además difiere del patrón del resto de tablas.
- `GAP-030` — `articles.category_id` y `datasets.category_id` son `NULL ON DELETE`; con soft delete el `SET NULL` no se dispara.
- `[inferred]` El dominio `DOM-shared` se asigna por ser usada por artículos y datasets; la tabla nace en la migración de periodismo.
