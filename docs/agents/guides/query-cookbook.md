---
id: GUIDE-query-cookbook
type: guide
status: derived
updated: 2026-12-18
---

# Receta: consultas frecuentes

| Pregunta | Archivo principal | Datos extra |
|---|---|---|
| Columnas de una tabla | ficha de la entidad (`db/entities/<dominio>/<tabla>.md`) §Columnas | — |
| Tipos, nulos, defaults | igual | — |
| Restricciones e índices | ficha de la entidad §Restricciones | `db/constraints.md` |
| Valores válidos de un enum | `db/enums.md` | ficha de la entidad |
| Relaciones declaradas por un modelo | ficha de la entidad §Relaciones declaradas | `db/relations/matrix.md` |
| Inversas declaradas o ausentes | ficha de la entidad §Relaciones entrantes | `gaps/undeclared-relations.md` |
| Qué tablas dependen de X | `db/relations/fk-graph.md` (filtrar Padre) | — |
| Qué pasa al borrar X | `guides/delete-semantics.md` | `db/relations/fk-graph.md` |
| Qué migración creó/alteró X | `db/migrations/index.md` | `db/migrations/<MIG>.md` |
| Qué falta por verificar | `gaps/index.md` | archivo de categoría |

## Preguntas de negocio típicas

| Pregunta | Ruta de lectura |
|---|---|
| ¿Fuentes de un artículo? | `ENT-article` §Relaciones (`REL-Article-sources`) → `ENT-article_source` → `ENT-source` |
| ¿Cómo se relaciona un artículo con etiquetas? | `ENT-article` (`REL-Article-tags`, BelongsToMany) → `ENT-article_tag` |
| ¿Qué datasets derivan de un pedido? | `ENT-dataset` §Columnas (`information_request_id`) → `db/relations/fk-graph.md` |
| ¿Qué análisis usan una versión de dataset? | `db/relations/fk-graph.md` (filtrar Padre `dataset_versions`) → `ENT-analysis_dataset_version` |
| ¿Cómo se estructura una encuesta? | `db/domains/surveys.md` → `ENT-survey`, `ENT-survey_question`, `ENT-survey_option`, `ENT-survey_submission`, `ENT-survey_answer` |
| ¿Evidencia de un claim? | `ENT-analysis_claim` (`REL-AnalysisClaim-sources`) → `ENT-claim_source` (`stance`, `excerpt`) → `ENT-source` |
| ¿Quién moderó qué? | `ENT-moderation_action` (`moderator_id`, `report_id`, `action_type`) y `ENT-report` |
| ¿Cómo se calcula la reputación? | `ENT-reputation_event` (`points`, `reason`) y `ENT-user.reputation_points` (`GAP-032`/sin trigger) |

## Advertencias

- Si la respuesta depende de una relación no declarada (`GAP-001`…`GAP-015`), citarlo y verificar el modelo en `src/models/`.
- `sessions` y `job_*` son tablas de framework: no son entidades de dominio.
- No asumir `ON DELETE` a partir de la relación del modelo; leer `fk-graph.md`.
