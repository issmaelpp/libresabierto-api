---
id: ENT-survey_answer
type: entity
domain: DOM-surveys
table: TBL-survey_answers
model: MDL-SurveyAnswer
migration: MIG-2026_12_15_000006
status: declared
sources:
  - database/migrations/2026_12_15_000006_create_survey_tables.rs
  - src/models (Modelo SurveyAnswer)
verified_against_code: false
related: [ENT-survey_submission, ENT-survey_question, ENT-survey_option, ENT-zone]
---

# ENT-survey_answer — `survey_answers`

**Resumen.** Respuesta individual a una pregunta dentro de una submission. Almacena el valor en columnas tipadas (`value_text`, `value_number`, `value_boolean`, `value_date`), opcionalmente con opción y zona.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `survey_answers` (`TBL-survey_answers`) |
| Modelo | `SurveyAnswer` (`MDL-SurveyAnswer`) |
| Dominio | `DOM-surveys` |
| Migración | `MIG-2026_12_15_000006` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `submission_id` | foreign_id | No | — | FK → `survey_submissions.id` CASCADE ON DELETE |
| `question_id` | foreign_id | No | — | FK → `survey_questions.id` CASCADE ON DELETE |
| `option_id` | foreign_id | Sí | — | FK → `survey_options.id` RESTRICT ON DELETE |
| `zone_id` | foreign_id | Sí | — | FK → `zones.id` RESTRICT ON DELETE; INDEX |
| `value_text` | text | Sí | — | |
| `value_number` | decimal(20,6) | Sí | — | |
| `value_boolean` | boolean | Sí | — | |
| `value_date` | date | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-survey_answers.submission_id` | `submission_id` | `TBL-survey_submissions.id` | CASCADE | `CON-survey_answers-submission_id_question_id_option_id` (primero) | No |
| `FK-survey_answers.question_id` | `question_id` | `TBL-survey_questions.id` | CASCADE | `IDX-survey_answers-question_id_option_id` | No |
| `FK-survey_answers.option_id` | `option_id` | `TBL-survey_options.id` | RESTRICT | Sin índice explícito | Sí |
| `FK-survey_answers.zone_id` | `zone_id` | `TBL-zones.id` | RESTRICT | `IDX-survey_answers-zone_id` | Sí |

## Relaciones declaradas (`SurveyAnswer`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-SurveyAnswer-submission` | `submission` | BelongsTo | `MDL-SurveySubmission` | `survey_answers.submission_id` |
| `REL-SurveyAnswer-question` | `question` | BelongsTo | `MDL-SurveyQuestion` | `survey_answers.question_id` |
| `REL-SurveyAnswer-option` | `option` | BelongsTo, opcional | `MDL-SurveyOption` | `survey_answers.option_id` |
| `REL-SurveyAnswer-zone` | `zone` | BelongsTo, opcional | `MDL-Zone` | `survey_answers.zone_id` |

## Relaciones entrantes

Ninguna.

## Restricciones e índices

- `CON-survey_answers-submission_id_question_id_option_id` — UNIQUE (`submission_id`, `question_id`, `option_id`)
- `CON-survey_answers_submission_question_optionless_unique` — UNIQUE parcial (`submission_id`, `question_id`) WHERE `option_id IS NULL`
- `IDX-survey_answers-zone_id`
- `IDX-survey_answers-question_id_option_id` — (`question_id`, `option_id`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-003` — `Zone` no declara `survey_answers`.
- `GAP-030` — `option_id` y `zone_id` son `RESTRICT`, y `zones` tiene soft delete: el borrado lógico de una zona no se bloquea aunque haya respuestas.
- `[inferred]` Coexistencia de UNIQUE completo y parcial: para `option_id` no nulo rige el UNIQUE de 3 columnas; para `option_id` nulo, el parcial. En PostgreSQL un UNIQUE con columna NULL no se aplica, de ahí el parcial.
- `[inferred]` `option_id` no tiene índice explícito; el índice `(question_id, option_id)` no comienza por `option_id`.
- `[inferred]` No hay CHECK que exija que al menos una columna `value_*` esté presente ni que corresponda al `question_type`.
- `[inferred]` `zone_id` permite capturar la zona del encuestado en preguntas de tipo `zone`, independientemente del `zone_id` de la encuesta.
