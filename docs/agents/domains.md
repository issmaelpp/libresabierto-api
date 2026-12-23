---
id: DOC-domains
type: reference
status: derived
updated: 2026-12-23
---

# Dominios funcionales

Agrupación de las 45 tablas en 11 dominios. La asignación de dominio es `derived`: agrupa por migración de origen y por afinidad funcional, no por una declaración explícita de la fuente.

| ID | Dominio | Propósito | Tablas | Migración principal |
|---|---|---|---|---|
| `DOM-identity` | Identidad y territorio | Cuentas, tokens de API, sesiones y zonas geográficas | 4 | `MIG-0001_01_01_000000`, `MIG-2026_12_15_000001`, `MIG-2026_12_15_000010` |
| `DOM-shared` | Catálogos compartidos | Organizaciones, licencias, categorías, etiquetas, medios | 5 | `MIG-2026_12_15_000002`, `MIG-2026_12_15_000004` |
| `DOM-journalism` | Periodismo | Artículos, revisiones, comentarios, reacciones, etiquetado | 5 | `MIG-2026_12_15_000002` |
| `DOM-sources` | Fuentes documentales | Fuentes y su vínculo con artículos | 2 | `MIG-2026_12_15_000003` |
| `DOM-open-data` | Datos abiertos | Datasets, versiones, recursos, etiquetado | 4 | `MIG-2026_12_15_000004` |
| `DOM-information-requests` | Pedidos de información | Solicitudes, documentos y eventos | 3 | `MIG-2026_12_15_000005` |
| `DOM-surveys` | Encuestas | Encuestas, preguntas, opciones, respuestas | 5 | `MIG-2026_12_15_000006` |
| `DOM-analysis` | Análisis y verificación | Análisis, claims, visualizaciones, vínculos con datasets y encuestas | 8 | `MIG-2026_12_15_000007`, `MIG-2026_12_15_000009` |
| `DOM-moderation` | Moderación | Reportes y acciones de moderación | 2 | `MIG-2026_12_15_000008` |
| `DOM-reputation` | Reputación | Eventos de puntos de reputación | 1 | `MIG-2026_12_15_000009` |
| `DOM-platform` | Infraestructura | Caché, colas y lotes de trabajos | 6 | `MIG-0001_01_01_000001`, `MIG-0001_01_01_000002` |

Total: 45 tablas.

## Entidades por dominio

### `DOM-identity`
`users` (`ENT-user`) · `api_tokens` (`ENT-api_token`) · `sessions` (`ENT-session`) · `zones` (`ENT-zone`)

### `DOM-shared`
`organizations` (`ENT-organization`) · `licenses` (`ENT-license`) · `categories` (`ENT-category`) · `tags` (`ENT-tag`) · `media` (`ENT-media`)

### `DOM-journalism`
`articles` (`ENT-article`) · `article_revisions` (`ENT-article_revision`) · `article_tag` (`ENT-article_tag`) · `article_comments` (`ENT-article_comment`) · `article_reactions` (`ENT-article_reaction`)

### `DOM-sources`
`sources` (`ENT-source`) · `article_source` (`ENT-article_source`)

### `DOM-open-data`
`datasets` (`ENT-dataset`) · `dataset_versions` (`ENT-dataset_version`) · `dataset_resources` (`ENT-dataset_resource`) · `dataset_tag` (`ENT-dataset_tag`)

### `DOM-information-requests`
`information_requests` (`ENT-information_request`) · `information_request_documents` (`ENT-information_request_document`) · `information_request_events` (`ENT-information_request_event`)

### `DOM-surveys`
`surveys` (`ENT-survey`) · `survey_questions` (`ENT-survey_question`) · `survey_options` (`ENT-survey_option`) · `survey_submissions` (`ENT-survey_submission`) · `survey_answers` (`ENT-survey_answer`)

### `DOM-analysis`
`analyses` (`ENT-analysis`) · `analysis_claims` (`ENT-analysis_claim`) · `analysis_visualizations` (`ENT-analysis_visualization`) · `analysis_comments` (`ENT-analysis_comment`) · `analysis_dataset_versions` (`ENT-analysis_dataset_version`) · `analysis_surveys` (`ENT-analysis_survey`) · `claim_source` (`ENT-claim_source`) · `claim_reviews` (`ENT-claim_review`)

### `DOM-moderation`
`reports` (`ENT-report`) · `moderation_actions` (`ENT-moderation_action`)

### `DOM-reputation`
`reputation_events` (`ENT-reputation_event`)

### `DOM-platform`
`cache` (`ENT-cache`) · `cache_locks` (`ENT-cache_lock`) · `jobs` (`ENT-job`) · `failed_jobs` (`ENT-failed_job`) · `job_batches` (`ENT-job_batch`) · `job_batch_jobs` (`ENT-job_batch_job`)

## Flujos entre dominios

| Flujo | Entidades implicadas |
|---|---|
| Usuario publica artículo | `users` → `articles` → `article_revisions` / `article_source` → `sources` |
| Usuario gestiona tokens de API | `users` → `api_tokens` |
| Usuario publica dataset | `users` → `datasets` → `dataset_versions` → `dataset_resources` |
| Pedido de información deriva en dataset | `information_requests` → `datasets` (`information_request_id`) → `dataset_versions` |
| Análisis reproducible | `analyses` → `analysis_dataset_versions` → `dataset_versions`; `analysis_surveys` → `surveys` |
| Claim respaldado por fuente | `analysis_claims` → `claim_source` → `sources`; `claim_reviews` ← `users` |
| Moderación | `reports` (`target_type`+`target_id`) → entidad reportada; `moderation_actions` → `reports` |
| Reputación | `reputation_events` ← `users`; `reference_type`+`reference_id` sin relación declarada |

Todos los flujos son `derived` a partir de FKs y relaciones documentadas. Ninguno está validado contra el código.
