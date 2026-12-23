---
id: ENT-analysis_claim
type: entity
domain: DOM-analysis
table: TBL-analysis_claims
model: MDL-AnalysisClaim
migration: MIG-2026_12_15_000007
status: declared
sources:
  - database/migrations/2026_12_15_000007_create_analysis_tables.rs
  - src/models (Modelo AnalysisClaim)
verified_against_code: false
related: [ENT-analysis, ENT-user, ENT-claim_source, ENT-claim_review]
---

# ENT-analysis_claim — `analysis_claims`

**Resumen.** Afirmación de un análisis (hipótesis o conclusión) con estado de validación. Se apoya en `claim_source` y se somete a `claim_reviews`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `analysis_claims` (`TBL-analysis_claims`) |
| Modelo | `AnalysisClaim` (`MDL-AnalysisClaim`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000007` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `analysis_id` | foreign_id | No | — | FK → `analyses.id` CASCADE ON DELETE |
| `author_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `kind` | enum | No | — | `ENM-analysis_claims_kind` |
| `title` | string | Sí | — | |
| `body` | text | No | — | |
| `status` | enum | No | `proposed` | `ENM-analysis_claims_status` |
| `hidden_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-analysis_claims.analysis_id` | `analysis_id` | `TBL-analyses.id` | CASCADE | `IDX-analysis_claims-analysis_id_kind_status` | No |
| `FK-analysis_claims.author_id` | `author_id` | `TBL-users.id` | RESTRICT | INDEX en columna (`GAP-035`) | No |

## Relaciones declaradas (`AnalysisClaim`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-AnalysisClaim-analysis` | `analysis` | BelongsTo | `MDL-Analysis` | `analysis_claims.analysis_id` |
| `REL-AnalysisClaim-author` | `author` | BelongsTo | `MDL-User` | `analysis_claims.author_id` |
| `REL-AnalysisClaim-sources` | `sources` | HasMany | `MDL-ClaimSource` | `foreign_key = claim_id` (`claim_source.claim_id`) |
| `REL-AnalysisClaim-reviews` | `reviews` | HasMany | `MDL-ClaimReview` | `foreign_key = claim_id` (`claim_reviews.claim_id`) |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-analysis` | `FK-analysis_claims.analysis_id` | CASCADE | Sí (`REL-Analysis-claims`) |
| `ENT-user` | `FK-analysis_claims.author_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-claim_source` | `FK-claim_source.claim_id` | CASCADE | Sí (`REL-AnalysisClaim-sources`) |
| `ENT-claim_review` | `FK-claim_reviews.claim_id` | CASCADE | Sí (`REL-AnalysisClaim-reviews`) |

Además, `reports`/`moderation_actions` pueden apuntar a un claim con `target_type = 'analysis_claim'` + `target_id` (`GAP-016`).

## Restricciones e índices

- `IDX-analysis_claims-analysis_id_kind_status` — (`analysis_id`, `kind`, `status`)
- INDEX de columna en `author_id` (`GAP-035`)

## Enumeraciones

- `ENM-analysis_claims_kind`: `hypothesis`, `conclusion` (sin default)
- `ENM-analysis_claims_status`: `proposed`, `confirmed`, `disputed`, `rejected` (default `proposed`)

## Vacíos y notas

- `GAP-001` — `User` no declara `analysis_claims`.
- `GAP-030` — `claim_source`/`claim_reviews` son `CASCADE` pero `analysis_claims` tiene soft delete: las fuentes y reviews sobreviven al borrado lógico.
- `[inferred]` `claim_reviews.verdict = agree` no actualiza automáticamente `analysis_claims.status`; no hay trigger documentado.
