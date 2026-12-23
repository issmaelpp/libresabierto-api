# LibresAbierto API

REST API built with Laravel for Rust.

## Development

```bash
cargo test
cargo run
```

The API routes are available under `/api/v1`. The application health route is `/up`.

## Authentication

`POST /api/v1/register` accepts `name`, `email`, `username`, `password`, and
`password_confirmation`; it returns a bearer token and queues an email verification link.
`POST /api/v1/login` accepts `email` and `password`. Both return a `token` and `user`.

Verification links expire after 60 minutes. `POST /api/v1/email/verification-notification`
resends a link for the authenticated user. Authenticated requests use
`Authorization: Bearer <token>`:

| Method | Endpoint | Purpose |
| --- | --- | --- |
| `GET` | `/api/v1/me` | Return the authenticated user |
| `POST` | `/api/v1/logout` | Revoke the current bearer token |

Tokens expire after 30 days. Set a strong `JWT_SECRET` in each environment. Registration is
limited to 5 requests per minute per IP; login is capped at 30 requests per minute per IP and
5 failed attempts per minute per email/IP pair. Verification links and resend requests are
limited to 6 per minute.

## Open data

Authenticated collaborators, editors and administrators can create draft datasets with
`POST /api/v1/datasets` (`title`, `description`, `organization_id`, `license_id`, `origin`,
`source_url`, `periodicity`). Datasets are listed with `GET /api/v1/datasets`, filtered by
`q` (title, slug and description), `license_id`, `origin`, organization, zone, category and
status; public callers only see published, non-hidden datasets. `GET /api/v1/datasets/{id}`
resolves the public organization, license and provenance metadata and returns only sealed
versions to public callers, while owners, editors and moderators also see drafts and
unsealed versions.

Versions are created with `POST /api/v1/datasets/{id}/versions` and automatically link to
their predecessor through `previous_version_id`. Publishing a dataset with
`POST /api/v1/datasets/{id}/publication` seals its existing versions. Versions on published
datasets stay unsealed and hidden until sealed with
`POST /api/v1/datasets/{id}/versions/{version_id}/publication`. Sealed versions are immutable:
`409` is returned for new resources or a second seal, and archived datasets reject new
versions and resources.

Resources are added with `POST /api/v1/datasets/{id}/versions/{version_id}/resources`.
Every new resource requires a canonical checksum (`sha256:<hex>`, `sha512:<hex>` or
`md5:<hex>`, stored lowercase) and either a `storage_path` or `download_url`.
`GET .../resources/{resource_id}/download` serves local files from private storage and
redirects (`302`) to external URLs. `GET .../resources/{resource_id}/verification` checks
local files against the declared checksum and size; external URLs return their declared
checksum metadata without server-side fetching. `GET .../versions/{version_id}/manifest`
returns the version's checksums, size, provenance and predecessor/successor lineage without
exposing private `storage_path` values.

## Information requests

Authenticated users with a verified email can create requests with
`POST /api/v1/information-requests` using `organization_id`, `subject`, `request_body`, and
optional `legal_basis`. Creation submits the request and records its initial `submitted` event
atomically. Users who haven't verified their email receive a `403` on these routes.

`GET /api/v1/information-requests` returns only the caller's paginated requests.
`GET /api/v1/information-requests/{id}` returns an owned request, its organization, its event
timeline and its documents. `POST /api/v1/information-requests/{id}/events` appends an event to
an owned request. Event `kind` accepts `submitted`, `acknowledged`, `partially_answered`,
`answered`, `rejected`, `no_response`, `deadline_extended`, `appealed`, `closed`, or `note`.
Notes require `note`; deadline extensions require `new_due_at`. Event timestamps are assigned by
the server, and state/cache changes are committed with the event. Events are append-only and
must follow valid state transitions; invalid transitions return `409` without recording events.

Request and response documents are attached with
`POST /api/v1/information-requests/{id}/documents` (`request`, `response`, `appeal` or `other`)
and listed with `GET /api/v1/information-requests/{id}/documents`. Only the owner can attach
documents; the owner and moderators can read them.

Requests are private by default. The owner can publish a non-draft request at an opaque token
with `POST /api/v1/information-requests/{id}/publication` and unpublish it with `DELETE` on the
same resource. The unauthenticated view at `GET /api/v1/information-requests/public/{public_url}`
(also `/api/v1/public/information-requests/{public_url}`) returns the timeline and document
metadata without requester identifiers, event authors, private notes or storage paths. Drafts,
hidden, deleted and unpublished requests return `404`.
