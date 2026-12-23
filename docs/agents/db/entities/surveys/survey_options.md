---
id: ENT-survey_option
type: entity
domain: DOM-surveys
table: TBL-survey_options
model: MDL-SurveyOption
migration: MIG-2026_12_15_000006
status: declared
sources:
  - database/migrations/2026_12_15_000006_create_survey_tables.rs
  - src/models (Modelo SurveyOption)
verified_against_code: false
related: [ENT-survey_question, ENT-survey_answer]
---

# ENT-survey_option — `survey_options`

**Resumen.** Opción de respuesta de una pregunta de selección, con etiqueta, valor opcional y posición.

## Identidad

| Campo | Valor |
|---|---|
| Tabla | `survey_options` (`TBL-survey_options`) |
| Modelo | `SurveyOption` (`MDL-SurveyOption`) |
| Dominio | `DOM-surveys` |
| Migración | `MIG-2026_12_15_000006` |
| Soft delete | No |

## Columnas

| Columna | Tipo | Nulos | Default | Restricciones / FK |
|---|---|---|---|---|
| `id` | id (PK) | No | — | PK |
| `question_id` | foreign_id | No | — | FK → `survey_questions.id` CASCADE ON DELETE |
| `label` | string | No | — | |
| `value` | string | Sí | — | |
| `position` | integer | No | `0` | |
| `created_at` | timestamp | Sí | — | `timestamps()` |
| `updated_at` | timestamp | Sí | — | `timestamps()` |

## Claves foráneas

| FK-ID | Columna | Destino | ON DELETE | Índice | Nulable |
|---|---|---|---|---|---|
| `FK-survey_options.question_id` | `question_id` | `TBL-survey_questions.id` | CASCADE | `IDX-survey_options-question_id_position` | No |

## Relaciones declaradas (`SurveyOption`)

| REL-ID | Nombre | Tipo | Destino | FK |
|---|---|---|---|---|
| `REL-SurveyOption-question` | `question` | BelongsTo | `MDL-SurveyQuestion` | `survey_options.question_id` |

## Relaciones entrantes

| Desde | FK | ON DELETE | Inversa declarada |
|---|---|---|---|
| `ENT-survey_question` | `FK-survey_options.question_id` | CASCADE | Sí (`REL-SurveyQuestion-options`) |
| `ENT-survey_answer` | `FK-survey_answers.option_id` | RESTRICT | **No** → `GAP-010` |

## Restricciones e índices

- `IDX-survey_options-question_id_position` — (`question_id`, `position`)

## Enumeraciones

Ninguna.

## Vacíos y notas

- `GAP-010` — `SurveyOption` no declara `answers`.
- `[inferred]` `value` es el valor almacenado o la clave de la opción; nullable. No hay UNIQUE por pregunta, por lo que `label`/`value` pueden repetirse.
- `[inferred]` `survey_answers.option_id` es `RESTRICT`: una opción usada no puede borrarse físicamente aunque borrar la pregunta haga `CASCADE` sobre las respuestas.
