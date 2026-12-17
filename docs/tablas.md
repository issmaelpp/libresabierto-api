# Esquema de tablas (migraciones)

Documento generado a partir de las migraciones Rust en `database/migrations/` para revisión.

> Notas:
> - `id()` crea una clave primaria autoincremental (bigint).
> - `timestamps()` agrega `created_at` y `updated_at` (timestamp, nullable según el esquema del framework).
> - `soft_deletes()` agrega `deleted_at` (timestamp, nullable).
> - `foreign_id("x")` crea una columna bigint para FK; se indica la referencia cuando aplica.
> - Las tablas marcadas como "macro del framework" se crean mediante macros de `laravel-rust` (`cache::tables!()` / `queue::tables!()`); sus columnas se documentan según la migración estándar del framework.
> - Cuando una migración altera una tabla existente, los cambios se reflejan en la tabla correspondiente y se indica el origen.

---

## 0001_01_01_000000_create_users_table.rs

### `users`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| name | string | No |  |
| email | string | No | UNIQUE |
| email_verified_at | timestamp | Sí |  |
| password | string | No |  |
| remember_token | remember_token (string) | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |

**Extensiones posteriores (ver `2026_12_15_000001_create_zones_and_extend_users.rs`):** `username`, `bio`, `role`, `zone_id`, `reputation_points`, `suspended_at`, `anonymized_at`, `deleted_at` + índices.

### `sessions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | string | No | PRIMARY KEY |
| user_id | big_integer | Sí | INDEX |
| ip_address | string(45) | Sí |  |
| user_agent | text | Sí |  |
| payload | long_text | No |  |
| last_activity | timestamp | No | INDEX |

---

## 0001_01_01_000001_create_cache_table.rs (macro del framework: `laravel::cache::tables!()`)

### `cache`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| key | string | No | PRIMARY KEY |
| value | medium_text | No |  |
| expiration | timestamp | No | INDEX |

### `cache_locks`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| key | string | No | PRIMARY KEY |
| owner | string | No |  |
| expiration | timestamp | No | INDEX |

---

## 0001_01_01_000002_create_jobs_table.rs (macro del framework: `laravel::queue::tables!()`)

### `jobs`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| queue | string | No |  |
| payload | long_text | No |  |
| attempts | integer | No | default 0 |
| reserved_at | timestamp | Sí |  |
| available_at | timestamp | No |  |
| created_at | timestamp | No |  |
|  |  |  | INDEX (`queue`, `id`) |

### `failed_jobs`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| job_id | string(36) | No | UNIQUE |
| connection | string | No |  |
| queue | string | No |  |
| payload | long_text | No |  |
| error | long_text | No |  |
| failed_at | timestamp | No |  |
|  |  |  | INDEX (`connection`, `queue`, `failed_at`) |

### `job_batches`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | string(36) | No | PRIMARY KEY |
| name | string | Sí |  |
| total_jobs | integer | No |  |
| pending_jobs | integer | No |  |
| failed_jobs | integer | No |  |
| options | long_text | No |  |
| created_at | timestamp | No |  |
| cancelled_at | timestamp | Sí |  |
| finished_at | timestamp | Sí |  |

### `job_batch_jobs`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| batch_id | string(36) | No | PK compuesta (`batch_id`, `job_id`) |
| job_id | string(36) | No | PK compuesta (`batch_id`, `job_id`) |
| status | string(16) | No |  |

---

## 2026_12_15_000001_create_zones_and_extend_users.rs

### `zones`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| name | string | No |  |
| slug | string | No | UNIQUE parcial: `zones_slug_active_unique` (slug) WHERE `deleted_at IS NULL` |
| kind | enum | No | `city`, `neighborhood`, `rural_area`, `other`; default `other` |
| parent_id | foreign_id -> `zones.id` | Sí | NULL ON DELETE; INDEX |
| description | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`name`, `deleted_at`) |

### `users` (alteración / columnas agregadas)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| username | string | No | UNIQUE |
| bio | text | Sí |  |
| role | enum | No | `citizen`, `collaborator`, `editor`, `moderator`, `admin`; default `citizen` |
| zone_id | foreign_id -> `zones.id` | Sí | NULL ON DELETE; INDEX |
| reputation_points | big_integer | No | default 0 |
| suspended_at | timestamp | Sí |  |
| anonymized_at | timestamp | Sí |  |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`role`, `zone_id`) |

---

## 2026_12_15_000002_create_journalism_tables.rs

### `media`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| uploader_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| storage_path | string | No |  |
| mime_type | string | No |  |
| size_bytes | big_integer | Sí |  |
| alt_text | text | Sí |  |
| checksum | string | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |

### `categories`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| name | string | No |  |
| slug | string | No | UNIQUE (columna) + UNIQUE parcial `categories_slug_active_unique` WHERE `deleted_at IS NULL` |
| description | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |

### `tags`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| name | string | No |  |
| slug | string | No |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |

### `articles`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| author_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE |
| editor_id | foreign_id -> `users.id` | Sí | NULL ON DELETE; INDEX |
| category_id | foreign_id -> `categories.id` | Sí | NULL ON DELETE |
| cover_media_id | foreign_id -> `media.id` | Sí | NULL ON DELETE; INDEX |
| title | string | No |  |
| slug | string | No | UNIQUE parcial `articles_slug_active_unique` WHERE `deleted_at IS NULL` |
| excerpt | text | Sí |  |
| body | long_text | No |  |
| kind | enum | No | `news`, `chronicle`, `opinion`, `fact_check`, `investigation`; default `news` |
| status | enum | No | `draft`, `in_review`, `published`, `archived`; default `draft` |
| published_at | timestamp | Sí |  |
| hidden_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`status`, `published_at`); INDEX (`author_id`, `status`); INDEX (`category_id`, `published_at`) |

### `article_revisions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| article_id | foreign_id -> `articles.id` | No | CASCADE ON DELETE |
| editor_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| title | string | No |  |
| body | long_text | No |  |
| change_summary | text | Sí |  |
| is_correction | boolean | No | default false |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`article_id`, `created_at`) |

### `article_tag` (pivote)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| article_id | foreign_id -> `articles.id` | No | CASCADE ON DELETE |
| tag_id | foreign_id -> `tags.id` | No | CASCADE ON DELETE |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`article_id`, `tag_id`); INDEX (`tag_id`) |

### `article_comments`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| article_id | foreign_id -> `articles.id` | No | CASCADE ON DELETE |
| user_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| parent_id | foreign_id -> `article_comments.id` | Sí | CASCADE ON DELETE |
| body | text | No |  |
| hidden_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`article_id`, `created_at`); INDEX (`parent_id`, `created_at`) |

### `article_reactions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| article_id | foreign_id -> `articles.id` | No | CASCADE ON DELETE |
| user_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| kind | enum | No | `useful`, `important` |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`article_id`, `user_id`, `kind`) |

---

## 2026_12_15_000003_create_sources_tables.rs

### `sources`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| created_by_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| title | string | No |  |
| publisher | string | Sí |  |
| url | string | Sí |  |
| archived_url | string | Sí |  |
| storage_path | string | Sí |  |
| kind | enum | No | `official`, `official_document`, `news_media`, `academic`, `citizen_record`, `dataset`, `other` |
| description | text | Sí |  |
| published_at | timestamp | Sí |  |
| retrieved_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`kind`, `published_at`) |

**Extensión posterior (ver `2026_12_15_000004_create_open_data_tables.rs`):** `organization_id` (FK nullable).

### `article_source` (pivote)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| article_id | foreign_id -> `articles.id` | No | CASCADE ON DELETE |
| source_id | foreign_id -> `sources.id` | No | CASCADE ON DELETE |
| note | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`article_id`, `source_id`); INDEX (`source_id`) |

---

## 2026_12_15_000004_create_open_data_tables.rs

### `organizations`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| name | string | No |  |
| slug | string | No | UNIQUE parcial `organizations_slug_active_unique` WHERE `deleted_at IS NULL` |
| kind | enum | No | `state`, `municipality`, `university`, `ngo`, `international`, `community`, `other`; default `other` |
| parent_id | foreign_id -> `organizations.id` | Sí | NULL ON DELETE; INDEX |
| website | string | Sí |  |
| description | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |

### `sources` (alteración / columnas agregadas)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| organization_id | foreign_id -> `organizations.id` | Sí | NULL ON DELETE; INDEX |

### `licenses`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| name | string | No |  |
| spdx_id | string | Sí | UNIQUE |
| url | string | Sí |  |
| allows_commercial_use | boolean | No | default true |
| allows_modifications | boolean | No | default true |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |

### `datasets`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| owner_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| organization_id | foreign_id -> `organizations.id` | Sí | NULL ON DELETE |
| license_id | foreign_id -> `licenses.id` | Sí | NULL ON DELETE; INDEX |
| zone_id | foreign_id -> `zones.id` | Sí | NULL ON DELETE |
| category_id | foreign_id -> `categories.id` | Sí | NULL ON DELETE; INDEX |
| title | string | No |  |
| slug | string | No | UNIQUE parcial `datasets_slug_active_unique` WHERE `deleted_at IS NULL` |
| description | text | Sí |  |
| status | enum | No | `draft`, `published`, `archived`; default `draft` |
| periodicity | enum | No | `unknown`, `daily`, `weekly`, `monthly`, `quarterly`, `yearly`, `irregular`, `static`; default `unknown` |
| origin | enum | No | `official_publication`, `information_request`, `community_collected`, `survey_derived`, `derived`, `other`; default `other` |
| source_url | string | Sí |  |
| published_at | timestamp | Sí |  |
| hidden_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`status`, `published_at`); INDEX (`organization_id`, `status`); INDEX (`zone_id`, `status`) |

**Extensión posterior (ver `2026_12_15_000009_create_reproducibility_and_audit_tables.rs`):** `information_request_id` (FK nullable).

### `dataset_versions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| dataset_id | foreign_id -> `datasets.id` | No | CASCADE ON DELETE |
| created_by_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| version_label | string | No |  |
| description | text | Sí |  |
| published_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`dataset_id`, `version_label`); INDEX (`dataset_id`, `published_at`) |

### `dataset_resources`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| dataset_version_id | foreign_id -> `dataset_versions.id` | No | CASCADE ON DELETE |
| name | string | No |  |
| description | text | Sí |  |
| format | enum | No | `csv`, `json`, `xlsx`, `pdf`, `geojson`, `xml`, `other`; default `other` |
| mime_type | string | Sí |  |
| storage_path | string | Sí |  |
| download_url | string | Sí |  |
| size_bytes | big_integer | Sí |  |
| checksum | string | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`dataset_version_id`, `format`) |

### `dataset_tag` (pivote)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| dataset_id | foreign_id -> `datasets.id` | No | CASCADE ON DELETE |
| tag_id | foreign_id -> `tags.id` | No | CASCADE ON DELETE |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`dataset_id`, `tag_id`); INDEX (`tag_id`) |

---

## 2026_12_15_000005_create_information_requests_tables.rs

### `information_requests`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| requester_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE |
| organization_id | foreign_id -> `organizations.id` | No | RESTRICT ON DELETE |
| reference_code | string | Sí |  |
| subject | string | No |  |
| request_body | long_text | No |  |
| legal_basis | string | Sí |  |
| status | enum | No | `draft`, `submitted`, `acknowledged`, `partially_answered`, `answered`, `rejected`, `no_response`, `appealed`, `closed`; default `draft` |
| submitted_at | timestamp | Sí |  |
| due_at | timestamp | Sí |  |
| answered_at | timestamp | Sí |  |
| appealed_at | timestamp | Sí |  |
| public_url | string | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`status`, `submitted_at`); INDEX (`organization_id`, `status`); INDEX (`requester_id`, `created_at`) |

### `information_request_documents`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| information_request_id | foreign_id -> `information_requests.id` | No | CASCADE ON DELETE |
| title | string | No |  |
| storage_path | string | No |  |
| mime_type | string | Sí |  |
| size_bytes | big_integer | Sí |  |
| received_at | timestamp | Sí |  |
| kind | enum | No | `request`, `response`, `appeal`, `other`; default `other` |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`information_request_id`, `received_at`) |

### `information_request_events`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| information_request_id | foreign_id -> `information_requests.id` | No | CASCADE ON DELETE |
| created_by_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| kind | enum | No | `submitted`, `acknowledged`, `partially_answered`, `answered`, `rejected`, `appealed`, `closed`, `note` |
| occurred_at | timestamp | No |  |
| note | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`information_request_id`, `occurred_at`) |

---

## 2026_12_15_000006_create_survey_tables.rs

### `surveys`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| creator_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| zone_id | foreign_id -> `zones.id` | Sí | NULL ON DELETE |
| title | string | No |  |
| slug | string | No | UNIQUE parcial `surveys_slug_active_unique` WHERE `deleted_at IS NULL` |
| description | text | Sí |  |
| status | enum | No | `draft`, `open`, `closed`, `archived`; default `draft` |
| allow_anonymous | boolean | No | default true |
| results_visibility | enum | No | `public`, `after_close`, `private`; default `after_close` |
| starts_at | timestamp | Sí |  |
| ends_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`status`, `starts_at`, `ends_at`); INDEX (`zone_id`, `status`) |

### `survey_questions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| survey_id | foreign_id -> `surveys.id` | No | CASCADE ON DELETE |
| prompt | text | No |  |
| help_text | text | Sí |  |
| question_type | enum | No | `text`, `textarea`, `number`, `boolean`, `single_choice`, `multiple_choice`, `date`, `rating`, `zone` |
| required | boolean | No | default false |
| position | integer | No | default 0 |
| scale_min | integer | Sí |  |
| scale_max | integer | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`survey_id`, `position`) |

### `survey_options`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| question_id | foreign_id -> `survey_questions.id` | No | CASCADE ON DELETE |
| label | string | No |  |
| value | string | Sí |  |
| position | integer | No | default 0 |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`question_id`, `position`) |

### `survey_submissions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| survey_id | foreign_id -> `surveys.id` | No | CASCADE ON DELETE |
| user_id | foreign_id -> `users.id` | Sí | CASCADE ON DELETE; INDEX |
| participant_hash | string(64) | Sí |  |
| submitted_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`survey_id`, `user_id`); UNIQUE (`survey_id`, `participant_hash`); INDEX (`survey_id`, `submitted_at`) |
|  |  |  | CHECK `survey_submissions_identity_check`: (`user_id` IS NOT NULL AND `participant_hash` IS NULL) OR (`user_id` IS NULL AND `participant_hash` IS NOT NULL) |

### `survey_answers`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| submission_id | foreign_id -> `survey_submissions.id` | No | CASCADE ON DELETE |
| question_id | foreign_id -> `survey_questions.id` | No | CASCADE ON DELETE |
| option_id | foreign_id -> `survey_options.id` | Sí | RESTRICT ON DELETE |
| zone_id | foreign_id -> `zones.id` | Sí | RESTRICT ON DELETE; INDEX |
| value_text | text | Sí |  |
| value_number | decimal(20,6) | Sí |  |
| value_boolean | boolean | Sí |  |
| value_date | date | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`submission_id`, `question_id`, `option_id`); INDEX (`question_id`, `option_id`) |
|  |  |  | UNIQUE parcial `survey_answers_submission_question_optionless_unique` (`submission_id`, `question_id`) WHERE `option_id IS NULL` |

---

## 2026_12_15_000007_create_analysis_tables.rs

### `analyses`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| author_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| zone_id | foreign_id -> `zones.id` | Sí | NULL ON DELETE; INDEX |
| title | string | No |  |
| slug | string | No | UNIQUE parcial `analyses_slug_active_unique` WHERE `deleted_at IS NULL` |
| summary | text | Sí |  |
| body | long_text | Sí |  |
| status | enum | No | `draft`, `open`, `published`, `archived`; default `draft` |
| published_at | timestamp | Sí |  |
| hidden_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`status`, `published_at`) |

### `analysis_claims`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| analysis_id | foreign_id -> `analyses.id` | No | CASCADE ON DELETE |
| author_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| kind | enum | No | `hypothesis`, `conclusion` |
| title | string | Sí |  |
| body | text | No |  |
| status | enum | No | `proposed`, `confirmed`, `disputed`, `rejected`; default `proposed` |
| hidden_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`analysis_id`, `kind`, `status`) |

### `analysis_visualizations`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| analysis_id | foreign_id -> `analyses.id` | No | CASCADE ON DELETE |
| title | string | No |  |
| description | text | Sí |  |
| chart_type | string | No |  |
| configuration | json | Sí |  |
| source_url | string | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`analysis_id`, `created_at`) |

### `analysis_comments`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| analysis_id | foreign_id -> `analyses.id` | No | CASCADE ON DELETE |
| user_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| parent_id | foreign_id -> `analysis_comments.id` | Sí | CASCADE ON DELETE |
| body | text | No |  |
| hidden_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
| deleted_at | timestamp | Sí | soft_deletes() |
|  |  |  | INDEX (`analysis_id`, `created_at`) |

---

## 2026_12_15_000008_create_moderation_tables.rs

### `reports`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| reporter_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE |
| resolved_by_id | foreign_id -> `users.id` | Sí | NULL ON DELETE; INDEX |
| target_type | enum | No | `article`, `article_comment`, `analysis`, `analysis_comment`, `analysis_claim`, `dataset`, `user` |
| target_id | big_integer | No |  |
| reason | enum | No | `spam`, `misinformation`, `harassment`, `privacy`, `copyright`, `off_topic`, `other`; default `other` |
| details | text | Sí |  |
| status | enum | No | `pending`, `reviewing`, `resolved`, `dismissed`; default `pending` |
| resolved_at | timestamp | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`status`, `created_at`); INDEX (`target_type`, `target_id`); UNIQUE (`reporter_id`, `target_type`, `target_id`) |

### `moderation_actions`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| moderator_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE |
| report_id | foreign_id -> `reports.id` | Sí | NULL ON DELETE; INDEX |
| target_type | enum | No | `article`, `article_comment`, `analysis`, `analysis_comment`, `analysis_claim`, `dataset`, `user` |
| target_id | big_integer | No |  |
| action_type | enum | No | `warn`, `hide`, `restore`, `suspend_user`, `unsuspend_user`, `dismiss_report` |
| reason | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | INDEX (`moderator_id`, `created_at`); INDEX (`target_type`, `target_id`) |

---

## 2026_12_15_000009_create_reproducibility_and_audit_tables.rs

### `datasets` (alteración / columnas agregadas)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| information_request_id | foreign_id -> `information_requests.id` | Sí | NULL ON DELETE; INDEX |

### `analysis_dataset_versions` (pivote)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| analysis_id | foreign_id -> `analyses.id` | No | CASCADE ON DELETE |
| dataset_version_id | foreign_id -> `dataset_versions.id` | No | RESTRICT ON DELETE; INDEX |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`analysis_id`, `dataset_version_id`) |

### `analysis_surveys` (pivote)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| analysis_id | foreign_id -> `analyses.id` | No | CASCADE ON DELETE |
| survey_id | foreign_id -> `surveys.id` | No | CASCADE ON DELETE; INDEX |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`analysis_id`, `survey_id`) |

### `claim_source` (pivote)
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| claim_id | foreign_id -> `analysis_claims.id` | No | CASCADE ON DELETE |
| source_id | foreign_id -> `sources.id` | No | RESTRICT ON DELETE; INDEX |
| stance | enum | No | `supports`, `contradicts`, `context` |
| excerpt | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`claim_id`, `source_id`) |

### `claim_reviews`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| claim_id | foreign_id -> `analysis_claims.id` | No | CASCADE ON DELETE |
| user_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE; INDEX |
| verdict | enum | No | `agree`, `disagree`, `needs_evidence` |
| comment | text | Sí |  |
| created_at | timestamp | Sí | timestamps() |
| updated_at | timestamp | Sí | timestamps() |
|  |  |  | UNIQUE (`claim_id`, `user_id`) |

### `reputation_events`
| Columna | Tipo | Nulos | Default / Restricciones |
|---|---|---|---|
| id | id (PK) | No | PK |
| user_id | foreign_id -> `users.id` | No | RESTRICT ON DELETE |
| points | integer | No |  |
| reason | enum | No | `article_published`, `dataset_published`, `analysis_published`, `claim_confirmed`, `report_upheld`, `manual_adjustment`, `other` |
| reference_type | string | Sí |  |
| reference_id | big_integer | Sí |  |
| created_at | timestamp | No | `use_current()` |
|  |  |  | INDEX (`user_id`, `created_at`) |

> Nota: esta tabla no define `updated_at` ni `deleted_at`; solo `created_at` con valor por defecto actual.

---

## Resumen de tablas

- `users` (creada + alterada)
- `sessions`
- `cache`
- `cache_locks`
- `jobs`
- `failed_jobs`
- `job_batches`
- `job_batch_jobs`
- `zones`
- `media`
- `categories`
- `tags`
- `articles`
- `article_revisions`
- `article_tag`
- `article_comments`
- `article_reactions`
- `sources` (creada + alterada)
- `article_source`
- `organizations`
- `licenses`
- `datasets` (creada + alterada)
- `dataset_versions`
- `dataset_resources`
- `dataset_tag`
- `information_requests`
- `information_request_documents`
- `information_request_events`
- `surveys`
- `survey_questions`
- `survey_options`
- `survey_submissions`
- `survey_answers`
- `analyses`
- `analysis_claims`
- `analysis_visualizations`
- `analysis_comments`
- `reports`
- `moderation_actions`
- `analysis_dataset_versions`
- `analysis_surveys`
- `claim_source`
- `claim_reviews`
- `reputation_events`
