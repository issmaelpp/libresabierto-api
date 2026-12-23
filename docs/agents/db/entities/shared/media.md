---
id: ENT-media
type: entity
domain: DOM-shared
table: TBL-media
model: MDL-Media
migration: MIG-2026_12_15_000002
status: declared
sources:
  - database/migrations/2026_12_15_000002_create_journalism_tables.rs
  - src/models (Modelo Media)
verified_against_code: false
related: [ENT-user, ENT-article]
---

# ENT-media — `media`

**Resumen.** Archivo almacenado (imagen, documento) con ruta, MIME, tamaño, texto alternativo y checksum. Usado como portada de artículos.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `media` (`TBL-media`) |
| Modelo | `Media` (`MDL-Media`) |
| Dominio | `DOM-shared` |
| Migración | `MIG-2026_12_15_000002` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `uploader_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `storage_path` | string | No | — | |
| `mime_type` | string | No | — | |
| `size_bytes` | big_integer | Sí | — | |
| `alt_text` | text | Sí | — | |
| `checksum` | string | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-media.uploader_id` | `uploader_id` | `TBL-users.id` | RESTRICT | `IDX-media-uploader_id` | No |

## Relaciones declaradas (`Media`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Media-uploader` | `uploader` | BelongsTo | `MDL-User` | `media.uploader_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-media.uploader_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-article` | `FK-articles.cover_media_id` | NULL | **No** → `GAP-004` |

## Restricciones e índices

- `IDX-media-uploader_id`

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-004` — `Media` no declara `articles` (portada), pese a `articles.cover_media_id`.
- `GAP-001` — `User` no declara `media`.
- `GAP-030` — `articles.cover_media_id` es `NULL ON DELETE`; con soft delete de `media` no se dispara.
- `[inferred]` `checksum` no tiene UNIQUE: puede haber archivos duplicados. No se especifica algoritmo de hash ni unicidad de `storage_path`.
- `[inferred]` El dominio `DOM-shared` es asignado; la tabla se crea en la migración de periodismo.
