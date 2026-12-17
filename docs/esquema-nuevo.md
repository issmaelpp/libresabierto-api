# Esquema actualizado de Libresabierto

## Comunidad y territorio

- `users`: identidad, rol, zona opcional, reputacion, suspension y anonimizacion. `name` no debe mostrarse publicamente por defecto.
- `zones`: barrio, ciudad o zona rural, jerarquia autorreferenciada y soft delete.
- `reputation_events`: registro append-only de puntos y motivo.

## Diario comunitario

- `categories`, `tags`, `articles`, `article_revisions`, `article_tag`, `article_comments`, `article_reactions`.
- `articles`: autor, editor opcional, categoria opcional, tapa multimedia, tipo, estado, moderacion y soft delete.
- `article_revisions`: correccion publica mediante `is_correction`.
- `media`: archivo subido por un usuario, trazabilidad y soft delete.

## Evidencia y fuentes

- `sources`: procedencia, creador, organizacion opcional, URL original, URL archivada y almacenamiento.
- `article_source`: relacion real entre articulos y fuentes.
- `claim_source`: relacion real entre afirmaciones y fuentes con postura y extracto.

## Datos abiertos

- `organizations`: organismo u entidad con jerarquia autorreferenciada.
- `licenses`, `datasets`, `dataset_versions`, `dataset_resources`, `dataset_tag`.
- `datasets`: origen, pedido de informacion opcional, categoria, territorio, licencia, periodicidad, moderacion y soft delete.
- Los recursos contienen el checksum; `dataset_resources.checksum` debe ser SHA-256.

## Pedidos de acceso a la informacion

- `information_requests`: solicitante, organismo, bases legales, estado cache, fechas y documentos.
- `information_request_documents`: solicitud, respuesta, apelacion u otro tipo.
- `information_request_events`: linea temporal que representa la fuente de verdad; append-only y con `new_due_at` obligatorio solo para `deadline_extended`.

## Encuestas y relevamientos

- `surveys`: creador, territorio opcional, estado, modo de respuesta, visibilidad de resultados y ocultamiento.
- `survey_questions`, `survey_options`, `survey_submissions`, `survey_answers`.
- `response_mode` acepta `anonymous` o `identified` y es `anonymous` por defecto.
- Las respuestas identificadas usan `user_id`; las anónimas usan solo `participant_hash` HMAC.
- Las entregas usan `submitted_on` como fecha UTC y no mantienen timestamps de edición.
- Las respuestas individuales no mantienen timestamps de edición.
- Las respuestas territoriales pueden referenciar `zone_id` sin identificar al participante.

## Analisis colaborativo

- `analyses`: autor, territorio, estado, moderacion y soft delete.
- `analysis_claims`: hipotesis o conclusiones con estado editorial y moderacion.
- `analysis_dataset_versions` y `analysis_surveys`: relacion reproducible con versiones exactas y encuestas.
- `analysis_surveys` incluye `data_cutoff_at`, el corte temporal exacto de los datos usados.
- `analysis_claims.locked_at` registra el bloqueo posterior a la primera revisión.
- Las visualizaciones pueden referenciar una versión exacta de dataset.
- `claim_reviews`: revision comunitaria unica por afirmacion y usuario.
- `analysis_visualizations`, `analysis_comments`.

## Moderacion

- `reports`: objetivo cerrado, motivo, estado y unico por reportante/objetivo.
- `moderation_actions`: accion cerrada, moderador y objetivo; registro de auditoria append-only sin soft delete.
- Encabezados públicos como encuestas y pedidos pueden ocultarse mediante `hidden_at`.
- `moderation_actions`, `information_request_events` y `reputation_events` rechazan actualizaciones y borrados mediante triggers PostgreSQL.

## Excepciones actuales

- La HMAC de envíos anónimos debe calcularse en una capa futura con una clave estable fuera de la base y de los backups. El identificador original no se almacena en `survey_submissions`.
- La autenticación y la verificación de email serán responsabilidad de handlers/guards futuros; las migraciones solo garantizan las columnas y reglas relacionales.
- `locked_at` bloquea el estado de la afirmación para que una capa futura impida editar su cuerpo; no aplica esa regla por sí solo.
- Los registros append-only no tienen `updated_at`: acciones de moderación, eventos de pedidos y eventos de reputación.
- Los índices parciales de slugs y respuestas sin opción se implementaron como SQL PostgreSQL, porque el schema builder no expone una cláusula WHERE.
- La opción `no_response` y `deadline_extended` forma parte de eventos de pedidos; `new_due_at` solo aplica a extensiones de plazo.
- Las reglas que todavía requieren handlers o acciones de aplicación están resumidas en [docs/reglas-de-aplicacion.md](docs/reglas-de-aplicacion.md).
- El soft delete de los slugs se aplica con indices parciales en tablas con `deleted_at`; las tablas sin soft delete usan unicidad normal.
- No se implementaron geometria, analytics, notificaciones, votos, busqueda avanzada, diccionario de datasets, Popolo, seeders, factories ni policies.
