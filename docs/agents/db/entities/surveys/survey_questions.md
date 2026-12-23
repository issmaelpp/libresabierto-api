---
id: ENT-survey_question
type: entity
domain: DOM-surveys
table: TBL-survey_questions
model: MDL-SurveyQuestion
migration: MIG-2026_12_15_000006
status: declared
sources:
  - database/migrations/2026_12_15_000006_create_survey_tables.rs
  - src/models (Modelo SurveyQuestion)
verified_against_code: false
related: [ENT-survey, ENT-survey_option, ENT-survey_answer]
---

# ENT-survey_question — `survey_questions`

**Resumen.** Pregunta de una encuesta con tipo de respuesta, obligatoriedad, orden y rango de escala opcional.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `survey_questions` (`TBL-survey_questions`) |
| Modelo | `SurveyQuestion` (`MDL-SurveyQuestion`) |
| Dominio | `DOM-surveys` |
| Migración | `MIG-2026_12_15_000006` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `survey_id` | foreign_id | No | — | FK → `surveys.id` CASCADE ON DELETE |
| `prompt` | text | No | — | |
| `help_text` | text | Sí | — | |
| `question_type` | enum | No | — | `ENM-survey_questions_question_type` |
| `required` | boolean | No | `false` | |
| `position` | integer | No | `0` | |
| `scale_min` | integer | Sí | — | |
| `scale_max` | integer | Sí | — | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-survey_questions.survey_id` | `survey_id` | `TBL-surveys.id` | CASCADE | `IDX-survey_questions-survey_id_position` | No |

## Relaciones declaradas (`SurveyQuestion`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-SurveyQuestion-survey` | `survey` | BelongsTo | `MDL-Survey` | `survey_questions.survey_id` |
| `REL-SurveyQuestion-options` | `options` | HasMany | `MDL-SurveyOption` | `foreign_key = question_id` (`survey_options.question_id`) |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-survey` | `FK-survey_questions.survey_id` | CASCADE | Sí (`REL-Survey-questions`) |
| `ENT-survey_option` | `FK-survey_options.question_id` | CASCADE | Sí (`REL-SurveyQuestion-options`) |
| `ENT-survey_answer` | `FK-survey_answers.question_id` | CASCADE | **No** → `GAP-010` |

## Restricciones e índices

- `IDX-survey_questions-survey_id_position` — (`survey_id`, `position`)

## Enumeraciones

- `ENM-survey_questions_question_type`: `text`, `textarea`, `number`, `boolean`, `single_choice`, `multiple_choice`, `date`, `rating`, `zone` (sin default)

## Vacíos y notas

- `GAP-010` — `SurveyQuestion` no declara `answers`.
- `GAP-030` — `CASCADE` con `surveys` soft delete: preguntas y respuestas no se eliminan al borrar lógicamente la encuesta.
- `[inferred]` `scale_min`/`scale_max` aplican a `rating`; no hay CHECK que lo restrinja ni que exija `scale_max >= scale_min`.
- `[inferred]` No hay UNIQUE sobre (`survey_id`, `position`): pueden repetirse posiciones.
- `[inferred]` `survey_answers.question_id` es `CASCADE`: borrar una pregunta borra respuestas ya emitidas.
