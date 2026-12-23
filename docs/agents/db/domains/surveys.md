---
id: DOM-surveys
type: domain
tables: [surveys, survey_questions, survey_options, survey_submissions, survey_answers]
status: derived
updated: 2026-12-18
---

# `DOM-surveys` — Encuestas

## Entidades

| TBL | ENT | Modelo | Migración | Ficha |
|---|---|---|---|---|
| `surveys` | `ENT-survey` | `Survey` | `MIG-2026_12_15_000006` | `db/entities/surveys/surveys.md` |
| `survey_questions` | `ENT-survey_question` | `SurveyQuestion` | `MIG-2026_12_15_000006` | `db/entities/surveys/survey_questions.md` |
| `survey_options` | `ENT-survey_option` | `SurveyOption` | `MIG-2026_12_15_000006` | `db/entities/surveys/survey_options.md` |
| `survey_submissions` | `ENT-survey_submission` | `SurveySubmission` | `MIG-2026_12_15_000006` | `db/entities/surveys/survey_submissions.md` |
| `survey_answers` | `ENT-survey_answer` | `SurveyAnswer` | `MIG-2026_12_15_000006` | `db/entities/surveys/survey_answers.md` |

## Diagrama ER

```mermaid
erDiagram
    USERS ||--o{ SURVEYS : creator_id
    ZONES |o--o{ SURVEYS : zone_id
    SURVEYS ||--o{ SURVEY_QUESTIONS : survey_id
    SURVEY_QUESTIONS ||--o{ SURVEY_OPTIONS : question_id
    SURVEYS ||--o{ SURVEY_SUBMISSIONS : survey_id
    USERS |o--o{ SURVEY_SUBMISSIONS : user_id
    SURVEY_SUBMISSIONS ||--o{ SURVEY_ANSWERS : submission_id
    SURVEY_QUESTIONS ||--o{ SURVEY_ANSWERS : question_id
    SURVEY_OPTIONS |o--o{ SURVEY_ANSWERS : option_id
    ZONES |o--o{ SURVEY_ANSWERS : zone_id
    SURVEYS ||--o{ ANALYSIS_SURVEYS : survey_id
```

## Puntos de atención

- **Anonimato**: `survey_submissions` tiene CHECK de identidad: exactamente uno de `user_id` o `participant_hash`. `allow_anonymous` en `surveys` es una bandera de negocio no aplicada por el esquema.
- **Unicidad de participación**: UNIQUE (`survey_id`, `user_id`) y UNIQUE (`survey_id`, `participant_hash`).
- **Respuestas**: `survey_answers` tiene UNIQUE (`submission_id`, `question_id`, `option_id`) y parcial (`submission_id`, `question_id`) `WHERE option_id IS NULL`. Valores en `value_text`/`value_number`/`value_boolean`/`value_date`, todos opcionales.
- **Borrado**: `user_id` CASCADE (`GAP-020`); `option_id` y `zone_id` RESTRICT; resto CASCADE.
- **Relaciones no declaradas**: `Survey` no declara `analyses` (`GAP-008`); `SurveyQuestion`/`SurveyOption` no declaran `answers` (`GAP-010`).
- **Enums**: `status` (`draft`/`open`/`closed`/`archived`), `results_visibility` (`public`/`after_close`/`private`), `question_type` (9 valores).
- `surveys.slug` único parcial; `surveys` con soft delete, hijos no.
