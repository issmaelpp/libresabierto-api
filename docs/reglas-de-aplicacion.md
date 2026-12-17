# Reglas pendientes de la capa de aplicación

Este documento registra invariantes que deberán aplicarse cuando se implementen handlers y lógica de negocio. No crea ni sustituye esa lógica.

## Encuestas y privacidad

- Participar en una encuesta exige un usuario autenticado con email verificado.
- El mecanismo de respuesta del envío debe coincidir con `surveys.response_mode`. En modo `identified`, se guarda `user_id`; en modo `anonymous`, se guarda únicamente `participant_hash`.
- El secreto usado para generar el HMAC debe ser estable, vivir fuera de la base de datos y mantenerse fuera de los backups de la base.
- No registrar respuestas anónimas en logs que incluyan IP ni hora exacta.
- Al publicar resultados agregados, suprimir cualquier celda con menos de cinco respuestas.
- No permitir editar preguntas u opciones una vez registrada la primera respuesta de la encuesta.

## Afirmaciones y moderación

- La primera revisión de una afirmación establece `analysis_claims.locked_at`. Una vez bloqueada, no permitir editar su cuerpo.
- Las acciones de moderación `hide`, `restore`, `suspend_user` y `unsuspend_user` deben actualizar `hidden_at` o `suspended_at` del objetivo en la misma transacción que registra `moderation_actions`.

## Reputación y pedidos de información

- `users.reputation_points` es un acumulado derivado de `reputation_events`; registrar el evento y actualizar el acumulado en una misma transacción.
- El estado de `information_requests`, junto con `answered_at` y `appealed_at`, deriva del último `information_request_event`; guardar el evento y actualizar esos campos en la misma transacción.

## Anonimización

- Para anonimizar una cuenta, reemplazar `name`, `email`, `username` y `bio`, conservar el contenido aportado y establecer `anonymized_at`.

