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

## Information requests

Authenticated users with a verified email can create requests with
`POST /api/v1/information-requests` using `organization_id`, `subject`, `request_body`, and
optional `legal_basis`. Creation submits the request and records its initial `submitted` event
atomically. Users who haven't verified their email receive a `403` on these routes.

`GET /api/v1/information-requests` returns only the caller's paginated requests.
`GET /api/v1/information-requests/{id}` returns an owned request, its organization, and its
event timeline. `POST /api/v1/information-requests/{id}/events` appends an event to an owned
request. Event `kind` accepts `submitted`, `acknowledged`, `partially_answered`, `answered`,
`rejected`, `no_response`, `deadline_extended`, `appealed`, `closed`, or `note`. Notes require
`note`; deadline extensions require `new_due_at`. Event timestamps are assigned by the server,
and state/cache changes are committed with the event.
