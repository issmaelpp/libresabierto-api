---
id: GAPS-index
type: index
status: derived
updated: 2026-12-23
---

# Registro de vacíos, contradicciones y ambigüedades

35 hallazgos. Ninguno debe resolverse por suposición: verificá en `database/migrations/`, `src/models/` o código de aplicación antes de actuar.

Categorías:

- **UR** — relación existente en el esquema (FK) no declarada en el modelo. Archivo: [undeclared-relations.md](undeclared-relations.md).
- **SC** — contradicción o inconsistencia dentro de las fuentes. Archivo: [contradictions.md](contradictions.md).
- **AMB** — información no determinable desde las fuentes. Archivo: [schema-ambiguities.md](schema-ambiguities.md).

## Tabla resumen

| GAP | Cat. | Resumen | Fichas afectadas |
|---|---|---|---|
| `GAP-001` | UR | `User`: 15 FKs entrantes sin inversa declarada | `users` |
| `GAP-002` | UR | `Category.datasets` ausente | `categories`, `datasets` |
| `GAP-003` | UR | `Zone`: faltan `datasets`, `surveys`, `analyses`, `survey_answers` | `zones` |
| `GAP-004` | UR | `Media.articles` ausente | `media`, `articles` |
| `GAP-005` | UR | `Article.reactions` ausente | `articles`, `article_reactions` |
| `GAP-006` | UR | `Organization`: faltan `sources`, `information_requests`, `children` | `organizations` |
| `GAP-007` | UR | `InformationRequest`: faltan `events`, `datasets` | `information_requests` |
| `GAP-008` | UR | `DatasetVersion.analyses`, `Survey.analyses`, `Dataset.analyses` ausentes | `datasets`, `dataset_versions`, `surveys` |
| `GAP-009` | UR | `ArticleComment` y `AnalysisComment` no declaran `children` | `article_comments`, `analysis_comments` |
| `GAP-010` | UR | `SurveyQuestion.answers` y `SurveyOption.answers` ausentes | `survey_questions`, `survey_options` |
| `GAP-011` | UR | `Source.claim_sources` ausente | `sources`, `claim_source` |
| `GAP-012` | UR | `Report.actions` ausente | `reports`, `moderation_actions` |
| `GAP-013` | UR | `Tag`: sin UNIQUE de `slug` y sin soft delete | `tags` |
| `GAP-014` | UR | `InformationRequestDocument`: sin `created_by_id` ni `deleted_at` | `information_request_documents` |
| `GAP-015` | UR | Pivotes `article_tag` y `dataset_tag` sin modelo | `article_tag`, `dataset_tag` |
| `GAP-016` | SC | `reports`/`moderation_actions` sin relación `morph` | `reports`, `moderation_actions` |
| `GAP-017` | SC | `reputation_events` sin `morph` y `reference_type` string libre | `reputation_events` |
| `GAP-018` | SC | `categories.slug`: UNIQUE de columna **y** parcial | `categories` |
| `GAP-019` | SC | `users.username` `NOT NULL` sin default en `ALTER` | `users` |
| `GAP-020` | SC | `survey_submissions.user_id` CASCADE vs resto RESTRICT | `survey_submissions`, `users` |
| `GAP-021` | SC | `reports` UNIQUE impide re-reportar el mismo objetivo | `reports` |
| `GAP-022` | SC | `sources.kind` sin default | `sources` |
| `GAP-023` | SC | Patrón N:M dual (`BelongsToMany` vs `HasMany` sobre pivote) | `articles`, `sources`, `analysis_*` |
| `GAP-024` | SC | `reports`/`moderation_actions` sin soft delete frente al resto | `reports`, `moderation_actions` |
| `GAP-025` | SC | `analyses.status` incluye `open` | `analyses` |
| `GAP-026` | SC | `sessions.user_id` sin FK | `sessions` |
| `GAP-027` | SC | `job_batch_jobs` sin FKs | `job_batch_jobs`, `job_batches`, `jobs` |
| `GAP-028` | AMB | Nulabilidad de `created_at`/`updated_at` de `timestamps()` | todas |
| `GAP-029` | AMB | Tipo exacto de `id()` / `foreign_id()` inferido como bigint | todas |
| `GAP-030` | AMB | Efecto del soft delete sobre FKs (`CASCADE`/`RESTRICT`/`SET NULL`) | 14 tablas con soft delete |
| `GAP-031` | AMB | Orden interno de migraciones/macro; mapeo modelo→tabla derivado | `migrations`, `entities` |
| `GAP-032` | AMB | Invariantes de columnas opcionales no especificados | `sources`, `dataset_resources`, `information_requests`, `analyses`, `survey_answers`, `reputation_events` |
| `GAP-033` | AMB | Columnas de tablas de framework no verificadas | `DOM-platform` |
| `GAP-034` | AMB | Índices sin nombre en la fuente → IDs derivados | `constraints` |
| `GAP-035` | AMB | Discrepancia entre INDEX en columna y bloque de índices | varias fichas (ver `constraints.md`) |

## Cómo citar un GAP

Al tocar una entidad con GAP abierto, referenciá el ID en el PR o en la nota de cambio: "confirma/cierra GAP-001 verificando `src/models/...`".
