---
id: ENT-claim_review
type: entity
domain: DOM-analysis
table: TBL-claim_reviews
model: MDL-ClaimReview
migration: MIG-2026_12_15_000009
status: declared
sources:
  - database/migrations/2026_12_15_000009_create_reproducibility_and_audit_tables.rs
  - src/models (Modelo ClaimReview)
verified_against_code: false
related: [ENT-analysis_claim, ENT-user]
---

# ENT-claim_review — `claim_reviews`

**Resumen.** Revisión de un usuario sobre un claim: veredicto (`agree`, `disagree`, `needs_evidence`), comentario opcional. Una por usuario y claim.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `claim_reviews` (`TBL-claim_reviews`) |
| Modelo | `ClaimReview` (`MDL-ClaimReview`) |
| Dominio | `DOM-analysis` |
| Migración | `MIG-2026_12_15_000009` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `claim_id` | foreign_id | No | — | FK → `analysis_claims.id` CASCADE ON DELETE |
| `user_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `verdict` | enum | No | — | `ENM-claim_reviews_verdict` |
| `comment` | text | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-claim_reviews.claim_id` | `claim_id` | `TBL-analysis_claims.id` | CASCADE | `CON-claim_reviews-claim_id_user_id` (primero) | No |
| `FK-claim_reviews.user_id` | `user_id` | `TBL-users.id` | RESTRICT | `IDX-claim_reviews-user_id` | No |

## Relaciones declaradas (`ClaimReview`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-ClaimReview-claim` | `claim` | BelongsTo | `MDL-AnalysisClaim` | `claim_reviews.claim_id` |
| `REL-ClaimReview-user` | `user` | BelongsTo | `MDL-User` | `claim_reviews.user_id` |

Inversa en `AnalysisClaim`: `REL-AnalysisClaim-reviews` (`HasMany ClaimReview`, `foreign_key = claim_id`).

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-claim_reviews-claim_id_user_id` — UNIQUE (`claim_id`, `user_id`)
- `IDX-claim_reviews-user_id`

## Enumeraciones

- `ENM-claim_reviews_verdict`: `agree`, `disagree`, `needs_evidence` (sin default)

## Vacíos y notas

- `GAP-001` — `User` no declara `claim_reviews`.
- `[inferred]` UNIQUE (`claim_id`, `user_id`) permite una sola revisión por usuario y claim; cambiar de veredicto exige actualizar la fila existente.
- `GAP-030` — `user_id` `RESTRICT` impide borrar físicamente un usuario con reviews, pero no con soft delete.
