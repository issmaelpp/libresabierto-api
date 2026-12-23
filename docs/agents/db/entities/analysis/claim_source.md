---
id: ENT-claim_source
type: pivot
domain: DOM-analysis
table: TBL-claim_source
model: MDL-ClaimSource
migration: MIG-2026_12_15_000009
status: declared
sources:
  - database/migrations/2026_12_15_000009_create_reproducibility_and_audit_tables.rs
  - src/models (Modelo ClaimSource)
verified_against_code: false
related: [ENT-analysis_claim, ENT-source]
---

# ENT-claim_source — `claim_source`

**Resumen.** Evidencia de una fuente sobre un claim: postura (`supports`, `contradicts`, `context`) y extracto. Pivote con atributos y modelo propio (`ClaimSource`).

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `claim_source` (`TBL-claim_source`) |
| Modelo | `ClaimSource` (`MDL-ClaimSource`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000009` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `claim_id` | foreign_id | No | — | FK → `analysis_claims.id` CASCADE ON DELETE |
| `source_id` | foreign_id | No | — | FK → `sources.id` RESTRICT ON DELETE; INDEX |
| `stance` | enum | No | — | `ENM-claim_source_stance` |
| `excerpt` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-claim_source.claim_id` | `claim_id` | `TBL-analysis_claims.id` | CASCADE | `CON-claim_source-claim_id_source_id` (primero) | No |
| `FK-claim_source.source_id` | `source_id` | `TBL-sources.id` | RESTRICT | `IDX-claim_source-source_id` | No |

## Relaciones declaradas (`ClaimSource`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ClaimSource-claim` | `claim` | BelongsTo | `MDL-AnalysisClaim` | `claim_source.claim_id` |
| `REL-ClaimSource-source` | `source` | BelongsTo | `MDL-Source` | `claim_source.source_id` |

Inversa en `AnalysisClaim`: `REL-AnalysisClaim-sources` (`HasMany ClaimSource`, `foreign_key = claim_id`).

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-claim_source-claim_id_source_id` — UNIQUE (`claim_id`, `source_id`)
- `IDX-claim_source-source_id`

## Enumeraciones

- `ENM-claim_source_stance`: `supports`, `contradicts`, `context` (sin default)

## Vacíos y notas

- `GAP-011` — `Source` no declara `claim_sources`.
- `[inferred]` El UNIQUE (`claim_id`, `source_id`) impide dos posturas distintas de la misma fuente sobre el mismo claim; una fuente no puede `supports` y `contradicts` a la vez.
- `GAP-030` — `source_id` `RESTRICT`; `sources` tiene soft delete, que no bloquea.
