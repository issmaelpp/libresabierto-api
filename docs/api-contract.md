# Contrato de la API (`/api/v1`)

Esta guía describe el contrato HTTP de la API de LibresAbierto para que un cliente
pueda integrarse sin leer el código Rust. La especificación OpenAPI 3.1 exacta se
sirve en:

- `GET /api/v1/openapi.yaml` (`application/yaml`)
- `GET /api/v1/openapi.json` (`application/json`)

## Transporte y versión

- Prefijo base: `/api/v1`.
- Cuerpos de petición y respuesta en JSON (`Content-Type: application/json`).
- Enviar `Accept: application/json` para que los errores de validación y de
  autenticación se respondan como JSON.
- Autenticación: `Authorization: Bearer <token>`.
- Los campos desconocidos en los cuerpos de entrada se ignoran.
- Las peticiones con JSON mal formado o tipos inválidos responden `400 Bad Request`.

## Códigos de estado

| Código | Cuándo | Cuerpo típico |
| --- | --- | --- |
| `200 OK` | Lecturas, actualizaciones y respuestas de acción | Recurso o `{ "message": "..." }` |
| `201 Created` | Creación con `POST` (`register`, recursos, eventos, reacciones, comentarios, envíos) | Recurso creado |
| `204 No Content` | Eliminación con `DELETE` (`tokens`, recursos, comentarios, publicaciones) | Vacío |
| `400 Bad Request` | JSON mal formado o cuerpo que no se puede deserializar | `{ "message": "..." }` |
| `401 Unauthorized` | Token ausente, inválido, vencido, revocado, o cuenta suspendida/anonimizada/eliminada | `{ "message": "Unauthenticated." }` |
| `403 Forbidden` | Email sin verificar o rol/permiso insuficiente | `{ "message": "..." }` |
| `404 Not Found` | Recurso inexistente, eliminado lógico, oculto o privado de otro usuario | `{ "message": "..." }` |
| `409 Conflict` | Bloqueo de estado o duplicado (afirmación bloqueada, encuesta con respuestas, envío/reporte/reacción duplicada, cuenta ya anonimizada) | `{ "message": "..." }` |
| `422 Unprocessable Content` | Fallo de validación de entrada | `{ "message": "...", "errors": { "campo": ["..."] } }` |
| `429 Too Many Requests` | Límite de tasa excedido | `{ "message": "Too Many Attempts." }` + cabeceras `Retry-After`, `X-RateLimit-Limit`, `X-RateLimit-Remaining` |

### Errores de validación (`422`)

```json
{
  "message": "The email field is required. (and 1 more error)",
  "errors": {
    "email": ["The email field is required."],
    "password": ["The password field confirmation does not match."]
  }
}
```

### Errores de dominio (`409`)

Las operaciones que violan una regla de estado responden `409 Conflict` con
`{ "message": "..." }` (por ejemplo, editar una afirmación bloqueada o eliminar
una solicitud de información que ya no es borrador).

## Fechas y horas

- Los campos de marca de tiempo (`created_at`, `updated_at`, `published_at`,
  `expires_at`, `revoked_at`, `submitted_at`, `due_at`, `answered_at`,
  `appealed_at`, `hidden_at`, `suspended_at`, `anonymized_at`, `locked_at`) se
  serializan como cadenas UTC RFC 3339, por ejemplo `2026-12-16T13:15:41Z`.
- Los campos de fecha de calendario (`submitted_on`, `value_date`) usan
  ISO-8601 `YYYY-MM-DD`.
- Las entradas de marca de tiempo requieren RFC 3339 con desplazamiento explícito.

## Paginación

Los listados paginados usan `?page=<entero desde 1>` y un orden determinista
(`created_at DESC, id DESC` o el orden propio del recurso más `id`). El sobre JSON
de `Paginator<T>` es:

```json
{
  "current_page": 1,
  "data": [],
  "first_page_url": "http://localhost/api/v1/articles?page=1",
  "from": null,
  "last_page": 1,
  "last_page_url": "http://localhost/api/v1/articles?page=1",
  "links": [
    { "url": null, "label": "&laquo; Previous", "page": null, "active": false },
    { "url": "http://localhost/api/v1/articles?page=1", "label": "1", "page": 1, "active": true },
    { "url": null, "label": "Next &raquo;", "page": null, "active": false }
  ],
  "next_page_url": null,
  "path": "http://localhost/api/v1/articles",
  "per_page": 20,
  "prev_page_url": null,
  "to": null,
  "total": 0
}
```

Los catálogos (`zones`, `categories`, `tags`, `organizations`, `licenses`) usan
`per_page = 50`; el resto de listados paginados usa `per_page = 20`.

## Autenticación y tokens

- `POST /api/v1/register` crea la cuenta (`role = citizen`) y devuelve un token
  Bearer con vencimiento a 30 días. También encola un email de verificación.
- `POST /api/v1/login` devuelve `{ token, token_type, expires_at, user }`.
  Rechaza cuentas suspendidas, anonimizadas o eliminadas con el mismo `422` que
  credenciales inválidas.
- Los tokens se guardan en `api_tokens`. Un token es válido solo si la fila
  existe, pertenece al usuario del JWT, no está revocado, no está vencido y la
  cuenta está activa (ni suspendida, ni anonimizada, ni eliminada).
- `POST /api/v1/logout` revoca el token actual.
- `POST /api/v1/logout-all` revoca todos los tokens activos del usuario.
- `GET /api/v1/tokens` lista los tokens del usuario; `DELETE /api/v1/tokens/{api_token}`
  revoca un token propio (`404` si pertenece a otro usuario).
- `POST /api/v1/email/verification-notification` reenvía el enlace de verificación
  (vence en 60 minutos).
- `GET /api/v1/email/verify/{id}/{hash}` verifica el email (enlace firmado).

### Recuperación y cambio de contraseña

- `POST /api/v1/forgot-password` con `{ "email": "..." }` responde siempre
  `200` con un mensaje genérico. Solo envía token si la cuenta está activa.
  El token vence en 60 minutos y es de un solo uso.
- `POST /api/v1/reset-password` con `{ "email", "token", "password", "password_confirmation" }`
  cambia la contraseña y revoca todos los tokens activos.
- `PATCH /api/v1/me/password` con `{ "current_password", "password", "password_confirmation" }`
  cambia la contraseña y revoca todos los tokens excepto el actual.

### Cambio de email

- `PATCH /api/v1/me/email` con `{ "current_password", "email" }` actualiza el
  email, limpia `email_verified_at`, revoca los demás tokens y envía un enlace de
  verificación al email nuevo. El email nuevo debe ser distinto y único.

### Anonimización

- `POST /api/v1/me/anonymize` con `{ "current_password", "confirmation": "ANONYMIZE" }`
  reemplaza nombre, email, username y bio, limpia la verificación y revoca todos
  los tokens. El contenido aportado se conserva.
- `POST /api/v1/users/{user}/anonymize` (admin) anonimiza otra cuenta.
- Repetir la anonimización responde `409`.

## Límites de tasa

| Endpoint | Límite | Bucket |
| --- | --- | --- |
| `POST /api/v1/register` | 5/min por IP | `register` |
| `POST /api/v1/login` | 30/min por IP + 5 intentos fallidos/min por email e IP | `login` |
| `POST /api/v1/forgot-password` | 5/min | `forgot-password` |
| `POST /api/v1/reset-password` | 5/min | `reset-password` |
| `GET /api/v1/email/verify/{id}/{hash}` | 6/min | `email-verification` |
| `POST /api/v1/email/verification-notification` | 6/min | `verification-resend` |
| `PATCH /api/v1/me/password` | 6/min | `password-update` |
| `PATCH /api/v1/me/email` | 6/min | `email-update` |
| `POST /api/v1/me/anonymize` | 3/min | `account-anonymize` |

## Roles y autorización

Roles en orden creciente: `citizen`, `collaborator`, `editor`, `moderator`, `admin`.
La autenticación no concede permisos por sí sola: cada ruta consulta una política.

| Recurso | Lectura pública | Crear | Editar | Transición / publicar | Eliminar | Moderar |
| --- | --- | --- | --- | --- | --- | --- |
| Catálogos (`zones`, `categories`, `tags`, `organizations`, `licenses`) | Cualquiera | `admin` (tags: `collaborator`+) | — | — | `admin` | — |
| Artículos | Publicados y no ocultos; autor/editor ve borradores propios; moderador/admin ve ocultos | `collaborator`+ | Autor en `draft`/`in_review` o `editor`/`admin` | Revisión: autor; Publicar/Archivar: `editor`/`admin` | Autor en `draft` o `admin` | `moderator`/`admin` |
| Comentarios y reacciones de artículos | Comentarios visibles de artículos visibles | Email verificado en artículo publicado | Autor del comentario (no oculto) | — | Autor o `admin` (comentarios); dueño (reacción) | `moderator`/`admin` |
| Datasets, versiones y recursos | Publicados y no ocultos con versiones selladas; dueño, `editor`/`admin` o `moderator` ve borradores y versiones sin sellar | `collaborator`+ | Dueño o `editor`/`admin`; versiones y recursos sellados son inmutables (`409`) | Publicar/archivar dataset y sellar versión: dueño, `editor`/`admin` | Dueño en `draft` o `admin` | `moderator`/`admin` |
| Encuestas, preguntas, envíos y resultados | `open`/`closed` y no ocultas; resultados según `results_visibility`; celdas con menos de 5 respuestas suprimidas | `collaborator`+ | Creador o `editor`/`admin`; preguntas bloqueadas con `409` tras la primera respuesta | Abrir/cerrar/archivar: creador, `editor`/`admin`; Responder: email verificado con encuesta `open` | Creador en `draft` o `admin` | `moderator`/`admin` |
| Análisis, afirmaciones, reseñas y comentarios | `open`/`published` y no ocultos; autor/editor ve borradores; moderador/admin ve ocultos | `collaborator`+ | Autor o `editor`/`admin`; cuerpo de afirmación bloqueado (`409`) tras primera reseña | Abrir/publicar/archivar: autor, `editor`/`admin`; Reseñar: `collaborator`+ y no autor de la afirmación | Autor en `draft` o `admin` | `moderator`/`admin` |
| Solicitudes de información | Solo `requester_id` (email verificado), salvo publicación pública saneada; borradores, ocultas y eliminadas no se exponen | Email verificado | `requester_id` solo en `draft` | Eventos y publicación: `requester_id` en `draft` no admite eventos salvo `submitted`; transición inválida `409` | `requester_id` solo en `draft` | `moderator`/`admin` vía moderación |
| Reportes | Reporter ve los propios (`GET /me/reports`); `moderator`/`admin` ve todos (`GET /reports`) | Email verificado; 1 reporte por reportero y objetivo (`409` duplicado) | — | Se resuelve con acciones de moderación | — | `moderator`/`admin` |
| Acciones de moderación | `moderator`/`admin` | `moderator`/`admin` (un moderador no suspende a otro moderador/admin) | Inmutable | — | Inmutable | `moderator`/`admin` |
| Usuarios | Perfil público (`PublicUser`) | — | Propio perfil (`PATCH /me`) | Rol: `admin` (no el propio); anonimizar: admin o la propia cuenta | — | `moderator`/`admin` (suspender) |

Los registro privados de otro usuario, borradores ajenos, contenido oculto y
recursos eliminados lógicamente responden `404` para no revelar su existencia.
Los recursos eliminados lógicamente (`deleted_at IS NOT NULL`) nunca aparecen.

## Reglas de dominio

- **Encuestas**: el envío en modo `identified` guarda `user_id`; en modo
  `anonymous` guarda solo `participant_hash` (HMAC-SHA256 con
  `SURVEY_HMAC_SECRET`). No se registran IP ni hora exacta de envíos anónimos.
  Los resultados agregados suprimen toda celda con menos de 5 respuestas.
- **Afirmaciones**: la primera reseña establece `locked_at`; después no se puede
  editar el cuerpo (`409`).
- **Moderación**: `hide`, `restore`, `suspend_user` y `unsuspend_user` actualizan
  `hidden_at` o `suspended_at` en la misma transacción que crea la acción de
  moderación. Suspender revoca todos los tokens del usuario.
- **Reputación**: publicar por primera vez un artículo/dataset/análisis o resolver
  un reporte a favor registra `reputation_events` y actualiza
  `users.reputation_points` en la misma transacción.
- **Datos abiertos**: cada versión enlaza de forma inmutable a su predecesora
  (`previous_version_id`). Publicar un dataset sella automáticamente sus
  versiones existentes; crear o sellar una versión en un dataset publicado se
  gestiona con `POST /datasets/{dataset}/versions/{version}/publication`, y una
  versión sin sellar solo es visible para su dueño, editores o moderadores. Las
  versiones selladas y los datasets archivados rechazan altas de recursos o
  versiones con `409`. Todo recurso nuevo exige un checksum canónico
  (`sha256`, `sha512` o `md5`; se normaliza a minúsculas) y responde con
  `download_path` y `verification_path` sin exponer `storage_path`. El manifiesto
  de versión expone checksums, tamaños, organismo, licencia, procedencia y
  versiones predecesora/sucesora. La descarga de archivos locales se sirve desde
  almacenamiento privado y las URL externas redirigen con `302`; la verificación
  calcula el checksum real de archivos locales y, para URL externas, devuelve
  solo los metadatos declarados sin realizar peticiones salientes. Las listas
  públicas solo muestran datasets publicados no ocultos y versiones selladas.
- **Solicitudes de información**: los eventos son append-only y solo se permiten
  transiciones válidas (`409` en caso contrario). El estado, `answered_at` y
  `appealed_at` se derivan del último evento y se guardan en la misma transacción
  que el evento. Los documentos (`request`, `response`, `appeal`, `other`) se
  adjuntan como metadatos y comparten la visibilidad de la solicitud. La
  publicación usa un token opaco (`public_url`) y la vista pública omite datos
  personales, notas privadas y rutas de almacenamiento; las solicitudes en
  `draft`, ocultas, eliminadas o no publicadas responden `404`.

## Endpoints

La lista completa de rutas, parámetros, cuerpos y respuestas está en
`docs/openapi.yaml`, servida por `/api/v1/openapi.yaml` y `/api/v1/openapi.json`.
