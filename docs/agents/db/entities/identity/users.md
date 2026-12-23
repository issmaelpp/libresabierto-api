---
id: ENT-user
type: entity
domain: DOM-identity
table: TBL-users
model: MDL-User
migration: MIG-0001_01_01_000000
status: declared
sources:
  - database/migrations/0001_01_01_000000_create_users_table.rs
  - database/migrations/2026_12_15_000001_create_zones_and_extend_users.rs
  - src/models (Modelo User)
verified_against_code: false
related: [ENT-zone, ENT-session, ENT-api_token, ENT-article, ENT-dataset, ENT-survey, ENT-analysis, ENT-report, ENT-reputation_event]
---

# ENT-user — `users`

**Resumen.** Cuenta de usuario con perfil, rol, zona, reputación y borrado lógico. Extendida por `MIG-2026_12_15_000001`.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `users` (`TBL-users`) |
| Modelo | `User` (`MDL-User`) |
| Dominio | `DOM-identity` |
| Migración original | `MIG-0001_01_01_000000` |
| Extensión | `MIG-2026_12_15_000001` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK | Origen |
|---|---|---|---|---|---|
| `id` | id (PK) | No | — | PK | `MIG-0001_01_01_000000` |
| `name` | string | No | — | | `MIG-0001_01_01_000000` |
| `email` | string | No | — | UNIQUE (`CON-users-email`) | `MIG-0001_01_01_000000` |
| `email_verified_at` | timestamp | Sí | — | | `MIG-0001_01_01_000000` |
| `password` | string | No | — | | `MIG-0001_01_01_000000` |
| `remember_token` | remember_token (string) | Sí | — | | `MIG-0001_01_01_000000` |
| `created_at` | timestamp | Sí | — | `timestamps()` | `MIG-0001_01_01_000000` |
| `updated_at` | timestamp | Sí | — | `timestamps()` | `MIG-0001_01_01_000000` |
| `username` | string | No | — | UNIQUE (`CON-users-username`) | `MIG-2026_12_15_000001` |
| `bio` | text | Sí | — | | `MIG-2026_12_15_000001` |
| `role` | enum | No | `citizen` | `ENM-users_role` | `MIG-2026_12_15_000001` |
| `zone_id` | foreign_id | Sí | — | FK → `zones.id` NULL ON DELETE; INDEX | `MIG-2026_12_15_000001` |
| `reputation_points` | big_integer | No | 0 | | `MIG-2026_12_15_000001` |
| `suspended_at` | timestamp | Sí | — | | `MIG-2026_12_15_000001` |
| `anonymized_at` | timestamp | Sí | — | | `MIG-2026_12_15_000001` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` | `MIG-2026_12_15_000001` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-users.zone_id` | `zone_id` | `TBL-zones.id` | NULL | `IDX-users-role_zone_id` (segundo campo) | Sí |

## Relaciones declaradas (`User`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-User-zone` | `zone` | BelongsTo, opcional | `MDL-Zone` | `users.zone_id` |
| `REL-User-articles` | `articles` | HasMany | `MDL-Article` | `foreign_key = author_id` |
| `REL-User-datasets` | `datasets` | HasMany | `MDL-Dataset` | `foreign_key = owner_id` |
| `REL-User-surveys` | `surveys` | HasMany | `MDL-Survey` | `foreign_key = creator_id` |
| `REL-User-survey_submissions` | `survey_submissions` | HasMany | `MDL-SurveySubmission` | `survey_submissions.user_id` |
| `REL-User-analyses` | `analyses` | HasMany | `MDL-Analysis` | `foreign_key = author_id` |
| `REL-User-reputation_events` | `reputation_events` | HasMany | `MDL-ReputationEvent` | `reputation_events.user_id` |
| `REL-User-reports` | `reports` | HasMany | `MDL-Report` | `foreign_key = reporter_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-zone` | `FK-users.zone_id` | NULL | Sí (`REL-User-zone`) |
| `ENT-article` | `FK-articles.author_id` | RESTRICT | Sí (`REL-User-articles`) |
| `ENT-dataset` | `FK-datasets.owner_id` | RESTRICT | Sí (`REL-User-datasets`) |
| `ENT-survey` | `FK-surveys.creator_id` | RESTRICT | Sí (`REL-User-surveys`) |
| `ENT-survey_submission` | `FK-survey_submissions.user_id` | CASCADE | Sí (`REL-User-survey_submissions`) |
| `ENT-analysis` | `FK-analyses.author_id` | RESTRICT | Sí (`REL-User-analyses`) |
| `ENT-reputation_event` | `FK-reputation_events.user_id` | RESTRICT | Sí (`REL-User-reputation_events`) |
| `ENT-report` | `FK-reports.reporter_id` | RESTRICT | Sí (`REL-User-reports`) |
| `ENT-media` | `FK-media.uploader_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-article` | `FK-articles.editor_id` | NULL | **No** → `GAP-001` |
| `ENT-article_revision` | `FK-article_revisions.editor_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-article_comment` | `FK-article_comments.user_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-article_reaction` | `FK-article_reactions.user_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-source` | `FK-sources.created_by_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-dataset_version` | `FK-dataset_versions.created_by_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-information_request` | `FK-information_requests.requester_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-information_request_event` | `FK-information_request_events.created_by_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-analysis_claim` | `FK-analysis_claims.author_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-analysis_comment` | `FK-analysis_comments.user_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-report` | `FK-reports.resolved_by_id` | NULL | **No** → `GAP-001` |
| `ENT-moderation_action` | `FK-moderation_actions.moderator_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-claim_review` | `FK-claim_reviews.user_id` | RESTRICT | **No** → `GAP-001` |
| `ENT-api_token` | `FK-api_tokens.user_id` | CASCADE | **No** → `GAP-001` |

`sessions.user_id` no es una FK real: solo columna indexada (`ENT-session`, `GAP-026`).

## Restricciones e índices

- `CON-users-email` — UNIQUE (`email`)
- `CON-users-username` — UNIQUE (`username`)
- `IDX-users-role_zone_id` — (`role`, `zone_id`)

## Enumeraciones

- `ENM-users_role`: `citizen`, `collaborator`, `editor`, `moderator`, `admin` (default `citizen`)

## Vacíos y notas

- `GAP-001` — 15 FKs entrantes hacia `users` sin relación inversa declarada en `User`.
- `GAP-019` — `username` es `NOT NULL` sin default agregado mediante `ALTER` en `MIG-2026_12_15_000001`.
- `GAP-020` — `survey_submissions.user_id` y `api_tokens.user_id` son `CASCADE` mientras el resto de FKs a `users` usa `RESTRICT` o `NULL ON DELETE`; `survey_submissions` y `api_tokens` no tienen soft delete, por lo que borrar físicamente un usuario elimina sus submissions y tokens.
- `[inferred]` `suspended_at` y `anonymized_at` son marcas de estado administrativo; no hay restricción de esquema que las relacione con `role` ni con `deleted_at`.
- `[inferred]` `reputation_points` se mantiene desnormalizado; `reputation_events` registra movimientos (`ENT-reputation_event`), pero la fuente no declara que se actualice en transacción.
