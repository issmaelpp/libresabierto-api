# LibreSabierto API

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
