# kuzop-api: API contract

Base path: `/api`, served by Caddy on the same origin as the site (`https://kuzop.com/api/...`).
All responses are JSON unless noted. Errors look like `{"error": "<code>"}`.

## Common rules

| Rule | Detail |
| --- | --- |
| Same origin | Every `POST` except `/api/newsletter/unsubscribe` must carry `Origin: https://kuzop.com` (or a loopback dev origin such as `http://127.0.0.1:1111`), or, when the browser sends no `Origin`, `Sec-Fetch-Site: same-origin`. Otherwise `403 {"error":"cross_origin_rejected"}`. A normal `fetch()` from the site satisfies this automatically. |
| Story ids | Must be in the allow-list loaded from `STORIES_FILE` and match `[A-Za-z0-9][A-Za-z0-9_-]{0,199}`. Unknown ids get `404 {"error":"unknown_story"}`. |
| Rate limits | Fixed 1-minute or 1-hour windows, per hashed visitor (IP + User-Agent) and per IP. Over the limit: `429 {"error":"rate_limited"}` with `Retry-After: 60`. |
| Body size | 4 KiB max. Larger: `413 {"error":"payload_too_large"}`. |
| Caching | `Cache-Control: no-store` everywhere except `/api/stats` (`public, max-age=60`). |
| Request id | Every response has `X-Request-Id` (an incoming one is kept). |
| Bots | Obvious bot User-Agents (crawlers, curl, headless browsers, empty UA) get normal responses but are not counted. |

Rate limits:

| Endpoint | Per visitor | Per IP |
| --- | --- | --- |
| `POST /api/views/{id}` | 60 / min | 240 / min |
| `POST /api/claps/{id}` | 30 / min | 120 / min |
| `POST /api/newsletter/subscribe` | 5 / hour | 20 / hour |
| `GET /api/stats` | 120 / min | 480 / min |
| `GET/POST` confirm, unsubscribe | 20 / min | 60 / min |

## Endpoints

### `GET /api/health`

`200 {"ok":true,"db":true}`; `503 {"ok":false,"db":false}` when the database is unreachable.

### `POST /api/views/{story_id}`

Counts one view. No body. A visitor (keyed HMAC of UTC day + client IP + User-Agent) counts at most
once per story per UTC day (07:00 Bangkok time). Raw IPs are never stored.

`200 {"views": 123}`. Errors: `403`, `404`, `429`.

### `GET /api/stats?ids=a,b,c`

Up to 50 comma separated ids (duplicates ignored). Unknown ids are left out of the response; known
ids with no activity return zeros.

```json
{"a": {"views": 10, "claps": 42}, "b": {"views": 0, "claps": 0}}
```

Errors: `400 {"error":"missing_ids"}`, `400 {"error":"too_many_ids"}` (more than 50), `429`.

### `POST /api/claps/{story_id}`

Body (`Content-Type: application/json`): `{"count": 1..10}`. One visitor (stable keyed HMAC of
client IP + User-Agent) can give at most 50 claps per story, as on Medium. Extra claps are ignored,
not rejected.

```json
{"claps": 153, "mine": 50, "added": 7, "max": 50}
```

- `claps`: story total. `mine`: this visitor's total for the story. `added`: claps accepted by this request.

Errors: `400 {"error":"invalid_body"}` (not JSON / wrong shape), `400 {"error":"invalid_count"}`, `403`, `404`, `429`.

Client tip: batch rapid clicks (for example, send after 500 ms idle, max 10 per request).

### `POST /api/newsletter/subscribe`

Body: `{"email": "reader@example.com", "lang": "th" | "en"}` (`lang` defaults to `th`).

Always `202 {"ok":true,"message":"If this address can receive email, a confirmation link is on its way."}`
for a valid request, whether the address is new, pending, confirmed or unsubscribed (no enumeration;
the email is sent in the background). A confirmation email (double opt-in) is sent to new or
previously unsubscribed addresses, and re-sent for pending ones at most every 10 minutes.

Errors: `400 {"error":"invalid_email"}`, `400 {"error":"invalid_lang"}`, `400 {"error":"invalid_body"}`, `403`, `429`.

When `RESEND_API_KEY` is unset the subscriber is stored as pending, the server logs
"email sending disabled", and the response is the same `202`.

### `GET /api/newsletter/confirm?token=...&lang=th|en`

Link from the confirmation email (valid 48 hours). Responds `303 See Other`:

| Result | Location |
| --- | --- |
| Confirmed (or already confirmed with the same link) | `/newsletter/confirmed/` or `/en/newsletter/confirmed/` (subscriber's language) |
| Invalid or expired token | `/newsletter/invalid/` or `/en/newsletter/invalid/` (from the `lang` query hint) |

### `GET /api/newsletter/unsubscribe?token=...&lang=th|en`
### `POST /api/newsletter/unsubscribe?token=...` (RFC 8058 one-click)

Link from every newsletter email; the same URL is in the `List-Unsubscribe` header together with
`List-Unsubscribe-Post: List-Unsubscribe=One-Click`. No Origin check (the token authenticates it).
Responds `303 See Other` to `/newsletter/unsubscribed/` (or `/en/...`), or `/newsletter/invalid/`
for a bad token.

## Pages the static site must provide

- `/newsletter/confirmed/`, `/en/newsletter/confirmed/`
- `/newsletter/unsubscribed/`, `/en/newsletter/unsubscribed/`
- `/newsletter/invalid/`, `/en/newsletter/invalid/`

## Stories file (`STORIES_FILE`)

Emitted by the static build (for example `public/stories.json`). Accepted shapes:

```json
{"stories": [
  {"id": "my-story-slug",
   "title": {"th": "ชื่อเรื่อง", "en": "Story title"},
   "url":   {"th": "/posts/my-story-slug/", "en": "/en/posts/my-story-slug/"}}
]}
```

`["id1", "id2"]` and a bare array of objects are also accepted. `title` and `url` may be a single
string or a `{th, en}` object; both are optional and are only used by `send-newsletter` (default
URLs: `/posts/{id}/` and `/en/posts/{id}/`; default title: the id). Use the post slug as the id.
The file is read at startup (the server refuses to start if it is missing or invalid) and reloaded
every 5 minutes and on `SIGHUP`; a broken file during reload keeps the previous list.

## Admin CLI

```sh
kuzop-api send-newsletter --story <id>          # dry run (default): prints recipients per language
kuzop-api send-newsletter --story <id> --send   # actually sends via Resend
kuzop-api migrate                               # apply migrations and exit
kuzop-api healthcheck                           # container HEALTHCHECK probe
```

Each confirmed subscriber gets an issue in their language, with a per-subscriber unsubscribe link and
`List-Unsubscribe` / `List-Unsubscribe-Post` headers. Sends are recorded per (story, subscriber), so
re-running only retries the ones that failed. `--pause-ms` (default 600) spaces requests to stay
under Resend's rate limit.

## Configuration

| Variable | Required | Default | Notes |
| --- | --- | --- | --- |
| `DATABASE_URL` / `DATABASE_URL_FILE` | yes | | PostgreSQL URL |
| `BIND_ADDR` | no | `0.0.0.0:8080` | |
| `HASH_SALT_SECRET` / `HASH_SALT_SECRET_FILE` | yes | | at least 32 chars; keys all visitor hashes and unsubscribe tokens. Changing it resets clap caps and breaks old unsubscribe links. |
| `RESEND_API_KEY` / `RESEND_API_KEY_FILE` | no | | unset = email disabled |
| `RESEND_FROM` | no | `kuzop <newsletter@kuzop.com>` | |
| `RESEND_API_BASE` | no | `https://api.resend.com` | point at a mock server for tests |
| `SITE_URL` | no | `https://kuzop.com` | used in email links and as the allowed origin |
| `STORIES_FILE` | yes | | path to the stories JSON |
| `TRUSTED_PROXY` | no | empty | CIDRs/IPs of the reverse proxy. `CF-Connecting-IP`, then the right-most untrusted `X-Forwarded-For` hop, are used only when the TCP peer is in this list. |
| `ALLOWED_ORIGINS` | no | `SITE_URL,http://127.0.0.1` | comma separated; loopback entries without a port match any port |
| `LOG_FORMAT` | no | text | `json` for structured logs |
| `RUST_LOG` | no | `info,sqlx=warn,tower_http=info` | |

## Privacy notes

- No raw IP address is written to the database or logs. Request logs contain method, path (never
  the query string, which can hold tokens), status, latency and request id.
- Views use a daily-rotating HMAC, so a visitor cannot be linked across days.
- Claps need a lifetime cap, so they use a stable HMAC of IP + User-Agent. It is keyed with
  `HASH_SALT_SECRET`; anyone holding both the database and the secret could brute-force IPv4
  addresses, so keep the secret out of backups of the database.
- Confirmation tokens are stored only as SHA-256 hashes. Unsubscribe tokens are not stored at all;
  they are an HMAC of the subscriber id and a random per-subscriber nonce.
- Never-confirmed subscribers are deleted 5 days after their link expires; view de-duplication rows
  after 48 hours.
