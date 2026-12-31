# kuzop-api: API contract

Base path: `/api`, served by Caddy on the same origin as the site (`https://kuzop.com/api/...`).
All responses are JSON unless noted. Errors look like `{"error": "<code>"}`.

## Common rules

| Rule | Detail |
| --- | --- |
| Same origin | Every `POST`, `PATCH` and `DELETE` except `/api/newsletter/unsubscribe` must carry `Origin: https://kuzop.com` (or, when `SITE_URL` is an `http://` dev site, a loopback origin such as `http://127.0.0.1:1111`), or, when the browser sends no `Origin`, `Sec-Fetch-Site: same-origin`. Otherwise `403 {"error":"cross_origin_rejected"}`. A normal `fetch()` from the site satisfies this automatically. |
| Story ids | Must be in the allow-list loaded from `STORIES_FILE` and match `[A-Za-z0-9][A-Za-z0-9_-]{0,199}`. Unknown ids get `404 {"error":"unknown_story"}`. |
| Rate limits | Fixed 1-minute or 1-hour windows, per hashed visitor (IP + User-Agent) and per IP. IPv6 addresses count per /64, and a whole /48 gets 4 times the "Per IP" limit. A refused request uses up no limit. Over the limit: `429 {"error":"rate_limited"}` with `Retry-After: 60`. |
| Body size | 4 KiB max. Larger: `413 {"error":"payload_too_large"}`. |
| Caching | `Cache-Control: no-store` everywhere except `/api/stats` (`public, max-age=10, stale-while-revalidate=60`) and `/api/stats/popular` (`public, max-age=60`). Cloudflare does not cache `/api` (`cf-cache-status: DYNAMIC`, checked on production 2026-12-21). |
| Request id | Every response has `X-Request-Id` (an incoming one is kept). |
| Email caps | Emails that visitors trigger (sign-in codes and newsletter confirmations) are capped for the whole site: 40 per hour and 90 per day by default. Confirmations get at most half of that, and one network (an IPv4 address or an IPv6 /48) at most a quarter, rounded up: 10 per hour and 23 per day. Over the network's share: `429`; over the site's: `503 {"error":"email_unavailable"}`. Counted in memory, so a restart starts over. Newsletter commands are not included. |
| Bots | Obvious bot User-Agents (crawlers, curl, headless browsers, empty UA) get normal responses but are not counted. |

Rate limits:

| Endpoint | Per visitor | Per IP |
| --- | --- | --- |
| `POST /api/views/{id}` | 60 / min | 240 / min |
| `POST /api/claps/{id}` | 30 / min | 120 / min |
| `POST /api/newsletter/subscribe` | 5 / hour | 20 / hour |
| `GET /api/stats`, `GET /api/stats/popular` (shared bucket) | 120 / min | 480 / min |
| `GET/POST` confirm, unsubscribe | 20 / min | 60 / min |
| `POST /api/auth/code` | 10 / hour | 40 / hour |
| `POST /api/auth/verify` | 10 / min | 40 / min |
| `/api/me`, `POST /api/auth/logout` (shared bucket) | 60 / min | 240 / min |

## Endpoints

### `GET /api/health`

`200 {"ok":true,"db":true}`; `503 {"ok":false,"db":false}` when the database is unreachable.

### `POST /api/views/{story_id}`

Counts one view. No body. A visitor (keyed HMAC of UTC day + client IP + User-Agent) counts at most
once per story per UTC day (07:00 Bangkok time). Raw IPs are never stored.

`200 {"views": 123, "claps": 45}`: the story's totals after this request (unchanged if the view was a
repeat or from a bot). Use them to update the counters on the page without another `/api/stats` call.
Errors: `403`, `404`, `429`.

### `GET /api/stats?ids=a,b,c`

Up to 50 comma separated ids (duplicates ignored). Unknown ids are left out of the response; known
ids with no activity return zeros.

```json
{"a": {"views": 10, "claps": 42}, "b": {"views": 0, "claps": 0}}
```

Errors: `400 {"error":"missing_ids"}`, `400 {"error":"too_many_ids"}` (more than 50), `429`.

`Cache-Control: public, max-age=10, stale-while-revalidate=60`: browsers reuse a response for 10 s
and may show a stale copy for up to 60 s more while refetching. After a view or clap, prefer the
totals returned by that POST over a cached `/api/stats` response.

### `GET /api/stats/popular?lang=th|en&window=7d|30d|all&limit=N`

Most popular stories, for the home page. Defaults: `lang=th`, `window=7d`, `limit=10` (1..50).

```json
[{"storyId": "my-story-slug", "views": 120, "claps": 340, "score": 160}]
```

- `score = views + 5 * clappers` over the window, where `clappers` is the number of distinct
  visitors who clapped (not the clap count, so one reader giving 50 claps cannot dominate).
  Ties: more views first, then story id. Only stories with `score > 0` are listed.
- `window`: `7d` and `30d` are the last 7 / 30 UTC days including today (per-day aggregates);
  `all` uses lifetime totals. `views` and `claps` in the response are for the same window.
- `lang`: only stories that have a version in that language (per the stories file; stories with
  no language info count as both). Stories no longer in the stories file are left out.
- **Fallback:** when fewer than 3 stories qualify, the response is `[]`. Views are only counted
  since the site went live (2026-12-21), so expect `[]` at first; the client should then show the
  latest stories instead.
- Cached in the server for 60 s per (lang, window, limit) and sent with
  `Cache-Control: public, max-age=60`.

Errors: `400 {"error":"invalid_lang"}`, `400 {"error":"invalid_window"}`, `400 {"error":"invalid_limit"}`, `429`.

### `POST /api/claps/{story_id}`

Body (`Content-Type: application/json`): `{"count": 1..10}`. One visitor (stable keyed HMAC of
client IP + User-Agent) can give at most 50 claps per story, as on Medium. Extra claps are ignored,
not rejected.

```json
{"views": 812, "claps": 153, "mine": 50, "added": 7, "max": 50}
```

- `views`, `claps`: story totals after this request (update the page from these).
- `mine`: this visitor's total for the story. `added`: claps accepted by this request.

Errors: `400 {"error":"invalid_body"}` (not JSON / wrong shape), `400 {"error":"invalid_count"}`, `403`, `404`, `429`.

Client tip: batch rapid clicks (for example, send after 500 ms idle, max 10 per request). When the page is
left, send what remains as several requests. `mine` in the response is the only count to rely on: claps
in a refused request (`429`, `5xx`) were not given.

### `POST /api/newsletter/subscribe`

Body: `{"email": "reader@example.com", "lang": "th" | "en"}` (`lang` defaults to `th`).

Always `202 {"ok":true,"message":"If this address can receive email, a confirmation link is on its way."}`
for a valid request, whether the address is new, pending, confirmed or unsubscribed (no enumeration).
The confirmation email (double opt-in) goes to every address, at most every 10 minutes each (an
unsubscribed address does not wait) and at most 5 times in 24 hours; after that `429 rate_limited`, whatever
the status of the address, so the answer says nothing about who subscribes. A failed send does not count.
This count is kept in memory: a restart forgets it. Confirmations go to every status, and that
includes confirmed subscribers, whose status and language stay as they are; skipping them would let the
answer or its timing show who is subscribed.

Errors: `400 {"error":"invalid_email"}`, `400 {"error":"invalid_lang"}`, `400 {"error":"invalid_body"}`, `403`, `429`,
`503 {"error":"email_unavailable"}` (the provider failed or the email cap is reached; the reader can retry at once).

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

## Accounts

Passwordless: the reader enters an email address, receives a 6-digit code, and entering it creates
the account (first time) and a session. The session token is only in the cookie
`__Host-kuzop_session` (`HttpOnly; Secure; SameSite=Lax`, 60 days, extended when used: `GET /api/me`,
`POST /api/recommend` and `POST /api/me/reads` extend it and send the cookie again, at most once a day); the database
holds its SHA-256. Codes are stored as a keyed HMAC. When `SITE_URL` is `http://` (local dev) the
cookie is `kuzop_session` without `Secure`.

The user object:

```json
{"ref": "3f9a1c07b2d4e8a1", "email": "reader@example.com", "display_name": null, "avatar_color": "clay",
 "newsletter": "off", "personalize": true, "owner": false}
```

`ref` names the account without its address (a keyed HMAC of the user id). A page that shows an account may
send it back as `?for=<ref>` with `PATCH /api/me`, `DELETE /api/me/reads` and `POST /api/auth/logout` with
`"all": true`. If another account is signed in by then, the answer is `409 {"error":"account_changed"}` and
nothing changes. Without `for` there is no such check.

### `POST /api/auth/code`

Body: `{"email": "...", "lang": "th" | "en"}`. `202 {"ok":true,"retry_after":60}`; the response is
the same whether or not an account exists. A code works for 10 minutes, once, from the moment its email was accepted. One address gets at
most one code per 60 s (asking sooner sends nothing, keeps the earlier code valid and returns the
seconds left) and 10 codes per 24 h, of which one network can ask for 5 (then `429`).

Wrong tries per code: 5 for the network that asked for it, which nobody else can use up, and 5 for all
other networks together, 3 for each. So a guesser has at most 10 in 1,000,000 per code and 100 in
1,000,000 per address in each 24 h window (it starts with the first code). Who asked is kept in memory:
after a restart the codes already sent allow 5 tries in total.

Errors: `400 invalid_email | invalid_lang | invalid_body`, `403`, `429`, `503 email_unavailable`
(email is disabled or the provider failed; the reader can retry at once).

### `POST /api/auth/verify`

Body: `{"email": "...", "code": "123456"}`. `200 {"user": {...}}` and sets the cookie.
`400 {"error":"invalid_code"}` for a wrong, used, expired or exhausted code.

### `POST /api/auth/logout`

Body: `{"all": false}`; `true` signs out every device. `200 {"ok":true}` and clears the cookie.

### `GET /api/me`

`200 {"user": {...}}`, or `200 {"user": null}` when signed out.

### `PATCH /api/me`

Any of `display_name` (up to 50 characters, `""` clears it), `avatar_color`
(`clay`, `ochre`, `moss`, `teal`, `indigo`, `plum`) `newsletter` (`off`, `th`, `en`) and
`personalize` (`false` also deletes the stored reading history). Fields left out do not change. `off` ends a
confirmed subscription; a sign-up still waiting for its confirmation link stays. Turning the newsletter on needs no confirmation email: signing in proved the address.
Returns the updated `{"user": {...}}`.

Send `newsletter` only when the reader changed it, with `?newsletter_was=off|th|en`: the value the page
showed before. If the subscription changed meanwhile (for example by an unsubscribe link) nothing is
written and the answer is `409 newsletter_changed`.

Errors: `400 invalid_name | invalid_color | invalid_newsletter | invalid_body`, `401 not_signed_in` (also when the
account was deleted meanwhile), `403`, `409 account_changed | newsletter_changed`, `429`.

The settings page sends only the fields the reader changed, so a page left open does not undo a change made
elsewhere.

### `DELETE /api/me`

Body: `{"email": "<the account's email>"}`. Permanently deletes the account, its sessions, its
reading history and its newsletter subscription. Errors: `400 email_mismatch`, `401`, `403`, `429`.

## Recommendations

A read is `["story-id", interest, seconds_ago]`. `interest` is 0 to 1 for how much was read, plus 0.5
when the reader clapped. Unknown stories and reads older than 365 days are ignored; at most 200 reads.

### `POST /api/recommend`

Body: `{"lang": "th" | "en", "current": "story-id", "limit": 6, "reads": [...]}`; only `lang` is required,
`limit` is 1 to 12, and `current` is the story on screen ("read next"). For signed-in readers the reads are
merged into the account's history and that history is used; otherwise they are used once and not stored.

`200 {"on": true, "signed_in": false, "items": [{"id", "title", "url", "desc", "date", "minutes", "thumb",
"because": {"title", "url"} | null}]}`. `on` is false when the account turned recommendations off; then only
`current` is used. `items` is empty with no history and no `current`. Stories already read are left out.

Errors: `400 invalid_lang | invalid_limit | too_many_reads | invalid_body`, `403`, `404 unknown_story`, `429`.

### `POST /api/me/reads`, `DELETE /api/me/reads`

`{"reads": [...]}` adds to the signed-in reader's history; `DELETE` clears it, and reads from before that
moment are refused afterwards (other devices may still hold them). `204`, or `401`, `403`, `429`.

## Traffic

### `POST /api/hit`

Body: `{"path": "/posts/x/", "source": "www.google.com"}`; `source` is the host of an external referrer or the
`utm_source`, empty for direct visits. Common names (`facebook`, `x`, `line`, `google`, `newsletter`, ...) count like their site. Counts one page view. Always `204`: bots, paths that are not pages of the
site and visits by a signed-in owner are ignored. No cookie. Errors: `400`, `403`, `429`.

### `GET /api/owner/stats?days=7|30|90`

Daily visitors and page views, top pages, sources (`search:`, `ai:`, `social:` prefixes, `newsletter`, else the host), countries
and devices. `groups` (`{"search": n, "ai": n, "social": n}`) are the visitors of each prefix over all
sources of the period; `sources` lists only the top 25. Days are Asia/Bangkok days. Only for accounts listed with `kuzop-api owner-add --email <address>`:
`401` signed out, `404` for other accounts.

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
string or a `{th, en}` object; both are optional. They are used by the newsletter commands (default
URLs: `/posts/{id}/` and `/en/posts/{id}/`; default title: the id) and by `/api/stats/popular`
to decide which languages a story exists in. Use the post slug as the id.
Optional `desc` (string or `{th, en}`), `tags`, `date` (unix seconds), `minutes` and `thumb` (image URLs 160, 320 and 640 px wide) feed
`/api/recommend`, which also reads the article pages (`url` + `index.html`) from the directory of this file;
without them it falls back to titles, tags and descriptions.
Optional `former` (array of ids the story had before its slug changed) keeps the newsletter from treating it
as a new story: what was baseline, in a sent digest or sent on its own under a former id counts.
The file is read at startup (the server refuses to start if it is missing or invalid) and reloaded
every 5 minutes and on `SIGHUP`; a broken file during reload keeps the previous list.

## Admin CLI

```sh
kuzop-api send-newsletter --story <id>          # dry run (default): prints recipients per language
kuzop-api send-newsletter --story <id> --send   # sends via Resend (needs NEWSLETTER_AUTOSEND=true)
kuzop-api newsletter-draft [--include <id>]... [--out-dir DIR]   # build a digest draft + previews; never sends
kuzop-api newsletter-send-draft --id <n>        # dry run (default): prints recipients per language
kuzop-api newsletter-send-draft --id <n> --send # sends (needs NEWSLETTER_AUTOSEND=true)
kuzop-api migrate                               # apply migrations and exit
kuzop-api healthcheck                           # container HEALTHCHECK probe
```

`send-newsletter` skips (and does not mark as sent) subscribers in a language the story has no version in.
It also leaves out whoever got the story in a digest (the digest in their language listed its address), under
its current or a `former` id, and prints how many.
Each confirmed subscriber gets an issue in their language, with a per-subscriber unsubscribe link and
`List-Unsubscribe` / `List-Unsubscribe-Post` headers. Sends are recorded per (story, subscriber), so
re-running only retries the ones that failed. Whoever unsubscribes or deletes the account before their
turn is skipped, and the send goes on. `--pause-ms` (default 600) spaces requests to stay
under Resend's rate limit.

**Sending is off by default.** Every real send (`send-newsletter --send`,
`newsletter-send-draft --send`) also requires `NEWSLETTER_AUTOSEND=true` in the environment of that
command, and is refused (exit 1) otherwise. Nothing sends automatically: there is no timer or hook,
only these manual commands.

### Digest drafts (new posts)

- The server records every id from the stories file in `story_catalog` (at startup and every
  5 minutes). The very first sync marks all existing stories as the baseline; they are never
  treated as new. Stories that appear later are "new".
- `newsletter-draft` collects the new stories that are not in any sent digest and that nobody received
  through `send-newsletter`, under their current or a `former` id (plus any `--include` ids), renders one digest per language (TH subscribers: stories with a Thai version;
  EN subscribers: stories with an English version; a language with no stories is skipped), stores
  it in `newsletter_drafts`, marks older unsent drafts `superseded`, and writes
  `draft-<id>-th.html` / `draft-<id>-en.html` previews (dummy unsubscribe link). If nothing is new
  it creates no draft. In the container, mount a writable directory for `--out-dir`.
- Stored bodies contain the placeholder `%%UNSUBSCRIBE_URL%%`; at send time it is replaced per
  recipient, and `List-Unsubscribe` / `List-Unsubscribe-Post` headers are added.
- `newsletter-send-draft --id <n> --send` sends to confirmed subscribers who have not received that
  draft (`newsletter_draft_sends`), then marks the draft `sent`; its stories are then no longer new.
  Re-running after failures retries only the failed recipients. Superseded or sent drafts are refused, and
  so is a draft with a story that `send-newsletter` sent after the draft was made.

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
| `ALLOWED_ORIGINS` | no | `SITE_URL`, plus `http://127.0.0.1` when `SITE_URL` is `http://` | comma separated; loopback entries without a port match any port |
| `MAIL_MAX_PER_HOUR` | no | `40` | cap on emails triggered by visitors, see "Email caps" |
| `MAIL_MAX_PER_DAY` | no | `90` | the same per 24 hours; keep it below the provider's daily quota |
| `CLEANUP_LAPSED_RESUBSCRIBES` | no | `true` | every hour, people who had unsubscribed, were signed up again and did not confirm within 5 days of the link expiring go back to `unsubscribed` |
| `LOG_FORMAT` | no | text | `json` for structured logs |
| `NEWSLETTER_AUTOSEND` | no | `false` | must be `true` for any newsletter command to really send |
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
- Traffic counts keep daily totals only. A visitor is an HMAC that includes the day, deleted after 48 hours, so
  nobody can be followed across days. The country comes from Cloudflare and is stored only as a daily total.
- Reading history is stored only for signed-in readers who left recommendations on, is used only for that
  reader, and is deleted 365 days after the last read, on request, or with the account.
- Never-confirmed subscribers are deleted 5 days after their link expires, except people who had
  unsubscribed before (see `CLEANUP_LAPSED_RESUBSCRIBES`); view de-duplication rows
  after 48 hours.
