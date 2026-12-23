---
id: ENT-survey
type: entity
domain: DOM-surveys
table: TBL-surveys
model: MDL-Survey
migration: MIG-2026_12_15_000006
status: declared
sources:
  - database/migrations/2026_12_15_000006_create_survey_tables.rs
  - src/models (Modelo Survey)
verified_against_code: false
related: [ENT-user, ENT-zone, ENT-survey_question, ENT-survey_submission, ENT-analysis_survey]
---

# ENT-survey — `surveys`

**Resumen.** Encuesta con creador, zona, estado, política de anonimato y visibilidad de resultados. Agrupa preguntas y respuestas (submissions).

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `surveys` (`TBL-surveys`) |
| Modelo | `Survey` (`MDL-Survey`) |
| Dominio | `DOM-surveys` |
| Migración | `MIG-2026_12_15_000006` |
| Soft delete | Sí (`deleted_at`) |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `creator_id` | foreign_id | No | — | FK → `users.id` RESTRICT ON DELETE; INDEX |
| `zone_id` | foreign_id | Sí | — | FK → `zones.id` NULL ON DELETE |
| `title` | string | No | — | |
| `slug` | string | No | — | UNIQUE parcial `CON-surveys_slug_active_unique` (`slug`) WHERE `deleted_at IS NULL` |
| `description` | text | Sí | — | |
| `status` | enum | No | `draft` | `ENM-surveys_status` |
| `allow_anonymous` | boolean | No | `true` | |
| `results_visibility` | enum | No | `after_close` | `ENM-surveys_results_visibility` |
| `starts_at` | timestamp | Sí | — | |
| `ends_at` | timestamp | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |
| `deleted_at` | timestamp | Sí | — | `soft_deletes()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-surveys.creator_id` | `creator_id` | `TBL-users.id` | RESTRICT | INDEX en columna (`GAP-035`) | No |
| `FK-surveys.zone_id` | `zone_id` | `TBL-zones.id` | NULL | `IDX-surveys-zone_id_status` | Sí |

## Relaciones declaradas (`Survey`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-Survey-creator` | `creator` | BelongsTo | `MDL-User` | `surveys.creator_id` |
| `REL-Survey-zone` | `zone` | BelongsTo, opcional | `MDL-Zone` | `surveys.zone_id` |
| `REL-Survey-questions` | `questions` | HasMany | `MDL-SurveyQuestion` | `survey_questions.survey_id` |
| `REL-Survey-submissions` | `submissions` | HasMany | `MDL-SurveySubmission` | `survey_submissions.survey_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-user` | `FK-surveys.creator_id` | RESTRICT | Sí (`REL-User-surveys`) |
| `ENT-survey_question` | `FK-survey_questions.survey_id` | CASCADE | Sí (`REL-Survey-questions`) |
| `ENT-survey_submission` | `FK-survey_submissions.survey_id` | CASCADE | Sí (`REL-Survey-submissions`) |
| `ENT-zone` | `FK-surveys.zone_id` | NULL | **No** → `GAP-003` |
| `ENT-analysis_survey` | `FK-analysis_surveys.survey_id` | CASCADE | **No** → `GAP-008` |

## Restricciones e índices

- `CON-surveys_slug_active_unique` — UNIQUE parcial (`slug`) WHERE `deleted_at IS NULL`
- `IDX-surveys-status_starts_at_ends_at` — (`status`, `starts_at`, `ends_at`)
- `IDX-surveys-zone_id_status` — (`zone_id`, `status`)
- INDEX de columna en `creator_id` (`GAP-035`)

## Enumeraciones

- `ENM-surveys_status`: `draft`, `open`, `closed`, `archived` (default `draft`)
- `ENM-surveys_results_visibility`: `public`, `after_close`, `private` (default `after_close`)

## Vacíos y notas

- `GAP-008` — `Survey` no declara `analyses`, pese a `analysis_surveys.survey_id`.
- `GAP-030` — `questions`/`submissions` son `CASCADE` pero `surveys` tiene soft delete: borrar lógicamente no elimina preguntas ni submissions.
- `[inferred]` `allow_anonymous` debe validarse contra `survey_submissions` (CHECK usuario XOR hash); el esquema no puede impedir una submission anónima en encuesta con `allow_anonymous = false`.
- `[inferred]` `results_visibility` no tiene enforcement en el esquema.
- `[inferred]` `ends_at` nullable; no hay validación de `ends_at > starts_at`.
