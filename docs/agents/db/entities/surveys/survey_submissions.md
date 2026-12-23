---
id: ENT-survey_submission
type: entity
domain: DOM-surveys
table: TBL-survey_submissions
model: MDL-SurveySubmission
migration: MIG-2026_12_15_000006
status: declared
sources:
  - database/migrations/2026_12_15_000006_create_survey_tables.rs
  - src/models (Modelo SurveySubmission)
verified_against_code: false
related: [ENT-survey, ENT-user, ENT-survey_answer]
---

# ENT-survey_submission — `survey_submissions`

**Resumen.** Respuesta completa de una encuesta. Identifica al participante por `user_id` (autenticado) **o** `participant_hash` (anónimo), garantizado por un CHECK.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `survey_submissions` (`TBL-survey_submissions`) |
| Modelo | `SurveySubmission` (`MDL-SurveySubmission`) |
| Dominio | `DOM-surveys` |
| Migración | `MIG-2026_12_15_000006` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `survey_id` | foreign_id | No | — | FK → `surveys.id` CASCADE ON DELETE |
| `user_id` | foreign_id | Sí | — | FK → `users.id` CASCADE ON DELETE; INDEX |
| `participant_hash` | string(64) | Sí | — | |
| `submitted_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-survey_submissions.survey_id` | `survey_id` | `TBL-surveys.id` | CASCADE | `IDX-survey_submissions-survey_id_submitted_at` | No |
| `FK-survey_submissions.user_id` | `user_id` | `TBL-users.id` | CASCADE | `IDX-survey_submissions-user_id` | Sí |

## Relaciones declaradas (`SurveySubmission`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-SurveySubmission-survey` | `survey` | BelongsTo | `MDL-Survey` | `survey_submissions.survey_id` |
| `REL-SurveySubmission-user` | `user` | BelongsTo, opcional | `MDL-User` | `survey_submissions.user_id` |
| `REL-SurveySubmission-answers` | `answers` | HasMany | `MDL-SurveyAnswer` | `foreign_key = submission_id` (`survey_answers.submission_id`) |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-survey` | `FK-survey_submissions.survey_id` | CASCADE | Sí (`REL-Survey-submissions`) |
| `ENT-user` | `FK-survey_submissions.user_id` | CASCADE | Sí (`REL-User-survey_submissions`) |
| `ENT-survey_answer` | `FK-survey_answers.submission_id` | CASCADE | Sí (`REL-SurveySubmission-answers`) |

## Restricciones e índices

- `CON-survey_submissions-survey_id_user_id` — UNIQUE (`survey_id`, `user_id`)
- `CON-survey_submissions-survey_id_participant_hash` — UNIQUE (`survey_id`, `participant_hash`)
- `CON-survey_submissions_identity_check` — CHECK `(user_id IS NOT NULL AND participant_hash IS NULL) OR (user_id IS NULL AND participant_hash IS NOT NULL)`
- `IDX-survey_submissions-user_id`
- `IDX-survey_submissions-survey_id_submitted_at` — (`survey_id`, `submitted_at`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-020` — `user_id` es `CASCADE` (a diferencia de las demás FKs a `users`, que son `RESTRICT` o `NULL ON DELETE`): borrar un usuario elimina sus submissions y, por tanto, sus respuestas. No es soft delete.
- `[inferred]` `participant_hash` es `string(64)`; la fuente no especifica el algoritmo de hash.
- `[inferred]` El CHECK admite cualquier momento; no exige que `user_id` corresponda a un usuario con `allow_anonymous = false`, etc.
- `[inferred]` Los UNIQUE compuestos con `NULL` permiten múltiples submissions anónimas con `participant_hash` distinto y múltiples con `user_id` distinto, como se espera; el CHECK impide que ambos sean nulos.
