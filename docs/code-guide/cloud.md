# DiabFoot Cloud Backend — Code Guide

This guide documents every live source file in [`cloud/`](file:///Users/reza/capstonediabfoot/cloud/): the PostgreSQL schema and the Go HTTP API server.

Companion design documents in [`cloud/`](file:///Users/reza/capstonediabfoot/cloud/) (reference only):
- [DATA_CONTRACT.md](file:///Users/reza/capstonediabfoot/cloud/DATA_CONTRACT.md) — versioned JSON upload envelope contract
- [README.md](file:///Users/reza/capstonediabfoot/cloud/README.md) — cloud setup/overview

---

## Core Architectural Rule: Storage-Only ("Dumb Store")

> **The cloud stores only — it never processes.**

- All clinical computation (step counting, thermal deltas, pressure summaries, alert episodes, prompt cooldowns) happens on the **patient Android app**.
- The Go server ([`main.go`](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L1-L6)) intentionally contains **no clinical logic**. Its sole responsibilities are:
  1. Verifying user identity (Google ID token, email/password with bcrypt, or dev auth when enabled) and issuing short-lived HS256 JWTs.
  2. Managing single-doctor-per-patient pairing codes and links.
  3. Serving the static, versioned prompt-thresholds config ([`config.go`](file:///Users/reza/capstonediabfoot/cloud/server/config.go#L7-L22), TD-8).
  4. Accepting versioned JSON envelopes from patient apps, storing them verbatim as `JSONB` in `data_uploads`, deduplicating retries via `Idempotency-Key`, and returning stored envelopes to the patient's linked doctor while writing an `audit_log` entry.
- Google identity (`google_sub`, `email`, `display_name`) lives **only** in the `users` table ([`schema.sql`](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L8-L19)). Clinical payloads and doctor patient lists use the pseudonymous `pseudo_id` (`PT-XXXXXXXX`) from `patient_profiles`.

---

## Live File Map

| File | Role |
|---|---|
| [schema.sql](file:///Users/reza/capstonediabfoot/cloud/schema.sql) | PostgreSQL v1 DDL (8 tables, `pgcrypto` extension, trigger for automatic `patient_profiles` creation, indexes) |
| [main.go](file:///Users/reza/capstonediabfoot/cloud/server/main.go) | Entry point, env validation, `server` struct, `http.ServeMux` route registration, `corsMiddleware` wrapper |
| [auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go) | JWT & role middleware, Google/email/dev auth handlers, `GET /v1/me`, shared JSON/error helpers |
| [cors.go](file:///Users/reza/capstonediabfoot/cloud/server/cors.go) | `WEB_ORIGIN`-driven CORS middleware for the doctor web SPA |
| [config.go](file:///Users/reza/capstonediabfoot/cloud/server/config.go) | Static versioned thresholds JSON endpoint (`GET /v1/config/thresholds`, TD-8) |
| [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go) | Patient pairing handlers and doctor pairing-code / patient-listing / upload-reading handlers |
| [uploads.go](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go) | Idempotent dumb-store upload handler (`POST /v1/uploads`) |
| [db.go](file:///Users/reza/capstonediabfoot/cloud/server/db.go) | `pgxpool` wrapper and all SQL queries matching `schema.sql` |

---

## HTTP Endpoints Summary

All routes are registered using Go 1.22+ method-prefixed patterns on `http.ServeMux` in [main.go](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L48-L69). Every route passes through `corsMiddleware` ([main.go](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L72)).

| Method & Path | Middleware | Handler | File | Purpose |
|---|---|---|---|---|
| `POST /v1/auth/google` | None (public) | `handleGoogleLogin` | [auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L184-L243) | Verify Google ID token (or dev token if `ALLOW_DEV_AUTH=true`), upsert user, return 7-day JWT |
| `POST /v1/auth/login` | None (public) | `handleEmailLogin` | [auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L97-L134) | Authenticate patient or doctor via email + bcrypt password, return 7-day JWT |
| `POST /v1/auth/register` | None (public) | `handleEmailRegister` | [auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L137-L179) | Register a new `patient` account with bcrypt password, return `201 Created` + JWT |
| `GET /v1/me` | `s.auth` | `handleMe` | [auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L245-L250) | Return authenticated `{user_id, role}` |
| `GET /v1/config/thresholds` | `s.auth` | `handleThresholdsConfig` | [config.go](file:///Users/reza/capstonediabfoot/cloud/server/config.go#L27-L31) | Serve static versioned thresholds JSON (`v1`) |
| `POST /v1/pairing/link` | `s.auth`, `s.role("patient")` | `handlePairingLink` | [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L23-L33) | Link authenticated patient to a doctor using a single-use 8-char code |
| `GET /v1/pairing/status` | `s.auth`, `s.role("patient")` | `handlePairingStatus` | [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L35-L42) | Return `{linked, doctor_name?}` for the authenticated patient |
| `DELETE /v1/pairing` | `s.auth`, `s.role("patient")` | `handlePairingUnlink` | [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L44-L50) | Soft-unlink the patient's active doctor (`active = FALSE`) and clear `patient_profiles.doctor_user_id` |
| `POST /v1/doctor/pairing-codes` | `s.auth`, `s.role("doctor")` | `handleCreatePairingCode` | [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L59-L66) | Generate a single-use 8-char pairing code valid for 30 days |
| `GET /v1/doctor/patients` | `s.auth`, `s.role("doctor")` | `handleListPatients` | [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L74-L92) | List the doctor's active patients (`patient_id`, `pseudo_id`, `linked_at`) |
| `GET /v1/doctor/patients/{patientId}/uploads` | `s.auth`, `s.role("doctor")` | `handlePatientUploads` | [pairing.go](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L94-L108) | Return up to 100 stored JSONB payloads for a linked patient and append an `audit_log` row |
| `POST /v1/uploads` | `s.auth`, `s.role("patient")` | `handleUpload` | [uploads.go](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go#L33-L81) | Store raw `JSONB` envelope verbatim; deduplicate on `Idempotency-Key` header |

---

## Middleware Pipeline

```
Incoming HTTP Request
  └─ corsMiddleware (cors.go)       — sets CORS headers if WEB_ORIGIN is set; short-circuits OPTIONS with 204
       └─ http.ServeMux (main.go)   — matches method + path
            ├─ [public]             — /v1/auth/google, /v1/auth/login, /v1/auth/register
            └─ s.auth (auth.go)     — validates Bearer HS256 JWT, sets ctxUserID & ctxRole
                 ├─ /v1/me, /v1/config/thresholds
                 └─ s.role(r) (auth.go) — enforces exact role match (403 Forbidden otherwise)
                      ├─ patient routes: /v1/pairing/*, /v1/uploads
                      └─ doctor routes:  /v1/doctor/*
```

- **`corsMiddleware`** ([cors.go](file:///Users/reza/capstonediabfoot/cloud/server/cors.go#L19-L41)): Reads `WEB_ORIGIN` on every request via `webOrigin()`. If empty, no CORS headers are added. If `*`, sets `Access-Control-Allow-Origin: *`. If it matches the request `Origin`, reflects `reqOrigin` and adds `Vary: Origin`. Allows methods `GET, POST, DELETE, OPTIONS`, headers `Authorization, Content-Type, Idempotency-Key`, and `Access-Control-Max-Age: 86400`. `OPTIONS` requests immediately return `204 No Content`. *(Note: line 27 has a redundant `|| origin == ""` inside `if origin != ""`.)*
- **`s.auth`** ([auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L31-L60)): Strips the `Bearer ` prefix from `Authorization`, parses the JWT with `HS256` only (`jwt.WithValidMethods([]string{"HS256"})`) using `s.jwtSecret`, requires non-empty `sub` and `role` string claims, and stores them under unexported context keys `ctxUserID` and `ctxRole`. Returns `401 Unauthorized` on any failure.
- **`s.role`** ([auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L62-L70)): Compares `roleFrom(r)` against the required role string (`"patient"` or `"doctor"`); returns `403 Forbidden` on mismatch.

---

## Authentication & Identity Model

All three login/registration endpoints issue an HS256 JWT signed with `JWT_SECRET` containing:

```json
{
  "sub": "<users.id UUID>",
  "role": "patient" | "doctor",
  "exp": "<unix timestamp, now + 7 days>"
}
```

And respond with `authResponse` ([auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L89-L94)): `{ "token", "role", "pseudo_id", "display_name" }` (last two `omitempty`).

1. **Google Sign-In (`POST /v1/auth/google`)**
   - Validates `id_token` via `google.golang.org/api/idtoken.Validate` against `GOOGLE_CLIENT_ID` (`s.googleAud`). If that fails and `GOOGLE_WEB_CLIENT_ID` (`s.googleWebAud`) is configured, retries validation against `s.googleWebAud` for the doctor web app ([auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L202-L206)).
   - Requires a non-empty `sub` claim.
   - Calls `db.UpsertGoogleUser(ctx, sub, email, name)`. New accounts default to role `'patient'`; promoting a Google user to `'doctor'` is a manual DB step in v1 ([auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L181-L183)).
2. **Email / Password Auth (`POST /v1/auth/register`, `POST /v1/auth/login`)**
   - Registration lowercases/trims email, requires `@` and password length `>= 6`, hashes with `bcrypt.DefaultCost`, and inserts into `users` with `google_sub = "email:" + strings.ToLower(email)` and `role = 'patient'` ([db.go](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L62-L86)). Duplicate emails return `409 Conflict`.
   - Login checks `LOWER(u.email) = LOWER($1)` and compares against `password_hash` via `bcrypt.CompareHashAndPassword` ([db.go](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L89-L108)). Missing users, empty hashes, or bad passwords all return `401 Unauthorized`.
3. **Dev Auth (`ALLOW_DEV_AUTH=true`)**
   - Bypasses Google token validation in `handleGoogleLogin` for five literal tokens ([auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L191-L200)):
     - `dev-doctor`, `dev-admin`, `dev-elka` → `sub = "dev-doctor-elka-sub"`, `elka@diabfoot.local`, `Dr. Elka` (and auto-promotes `users.role` to `'doctor'` at [auth.go](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L227-L230)).
     - `dev-patient`, `dev-reza` → `sub = "dev-patient-reza-sub"`, `reza@diabfoot.local`, `Reza` (`patient`).
   - Also lets `main()` start without `GOOGLE_CLIENT_ID` or `GOOGLE_WEB_CLIENT_ID` ([main.go](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L36-L38)).

---

## Database Schema ([schema.sql](file:///Users/reza/capstonediabfoot/cloud/schema.sql))

Requires PostgreSQL 13+ and enables `pgcrypto` ([schema.sql](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L5)).

| Table | Lines | Purpose & Key Constraints |
|---|---|---|
| `users` | [L11-L19](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L11-L19) | One row per human. `id UUID PK`, `role CHECK ('patient','doctor') DEFAULT 'patient'`, `google_sub TEXT UNIQUE` (also stores `"email:<addr>"` for email auth), `email`, `display_name`, `password_hash` (bcrypt), `created_at`. |
| `doctor_profiles` | [L24-L28](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L24-L28) | Optional doctor metadata (`user_id PK FK → users`, `clinic_name`, `created_at`). *(Defined in schema; not currently queried by the Go server.)* |
| `patient_profiles` | [L30-L38](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L30-L38) | Patient pseudonym & linked doctor. `user_id PK FK → users`, `pseudo_id UNIQUE DEFAULT 'PT-' \|\| upper(substr(md5(random()::text), 1, 8))`, `doctor_user_id FK → users ON DELETE SET NULL`, `linked_at`, `created_at`. |
| `doctor_patients` | [L61-L69](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L61-L69) | 1 doctor : N patients. `UNIQUE (patient_id)` enforces **at most 1 doctor per patient** at the DB level. `active BOOLEAN DEFAULT TRUE`. Index: `idx_doctor_patients_doctor (doctor_id)`. |
| `pairing_codes` | [L74-L83](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L74-L83) | Single-use 8-char codes (`code UNIQUE`), `doctor_id FK → users`, `expires_at DEFAULT now() + INTERVAL '30 days'`, `used_by FK → users`, `used_at`. Index: `idx_pairing_codes_doctor (doctor_id)`. |
| `device_registry` | [L88-L96](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L88-L96) | Insole pair MAC addresses per patient (`left_address`, `right_address`, `first_seen`, `last_seen`, `UNIQUE (patient_id, left_address, right_address)`). *(Defined in schema; not currently queried by the Go server.)* |
| `data_uploads` | [L106-L117](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L106-L117) | **The dumb store.** `patient_id FK → users`, `idempotency_key UNIQUE` (retry safety), `schema_version`, `kind CHECK ('daily_batch')`, `payload JSONB`, `payload_from`, `payload_to`, `received_at`. Index: `idx_uploads_patient_time (patient_id, payload_from DESC)`. |
| `audit_log` | [L123-L131](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L123-L131) | Records every doctor read of patient data (`actor_id FK → users`, `action`, `target_id`, `detail JSONB`, `at`). Patient appends are intentionally not audited. Index: `idx_audit_actor (actor_id, at DESC)`. |

### Trigger: Automatic Patient Profile Creation

[`create_patient_profile()`](file:///Users/reza/capstonediabfoot/cloud/schema.sql#L40-L55) runs via `trg_user_create_patient_profile` (`AFTER INSERT ON users FOR EACH ROW`). Whenever a row with `NEW.role = 'patient'` is inserted, it inserts a matching `patient_profiles` row (`ON CONFLICT (user_id) DO NOTHING`), automatically generating `pseudo_id`.

---

## File-by-File Walkthrough

### 1. [`cloud/server/main.go`](file:///Users/reza/capstonediabfoot/cloud/server/main.go)

- **`server` struct** ([L15-L20](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L15-L20)): holds `*DB`, `jwtSecret []byte`, `googleAud string`, `googleWebAud string`.
- **`getenv(key, fallback)`** ([L22-L27](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L22-L27)): returns env var or fallback when empty.
- **Environment variables** ([L30-L38](file:///Users/reza/capstonediabfoot/cloud/server/main.go#L30-L38)):
  - Required: `DATABASE_URL`, `JWT_SECRET`
  - Required unless `ALLOW_DEV_AUTH=true`: at least one of `GOOGLE_CLIENT_ID` or `GOOGLE_WEB_CLIENT_ID`
  - Optional: `ADDR` (default `:8080`), `WEB_ORIGIN` (read in `cors.go`), `ALLOW_DEV_AUTH`
- Connects via `NewDB(dbURL)`, defers `db.Close()`, registers all 12 routes, and starts `http.ListenAndServe(addr, corsMiddleware(mux))`.

### 2. [`cloud/server/auth.go`](file:///Users/reza/capstonediabfoot/cloud/server/auth.go)

- **Context helpers** ([L19-L27](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L19-L27)): `ctxUserID`, `ctxRole`, `userIDFrom(r)`, `roleFrom(r)`.
- **Middleware**: `auth` ([L31-L60](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L31-L60)) and `role` ([L62-L70](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L62-L70)).
- **Types**: `authRequest`, `emailLoginRequest`, `registerRequest`, `authResponse` ([L74-L94](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L74-L94)).
- **Handlers**: `handleEmailLogin` ([L97-L134](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L97-L134)), `handleEmailRegister` ([L137-L179](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L137-L179)), `handleGoogleLogin` ([L184-L243](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L184-L243)), `handleMe` ([L245-L250](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L245-L250)).
- **Shared helpers** ([L254-L282](file:///Users/reza/capstonediabfoot/cloud/server/auth.go#L254-L282)):
  - `writeJSON(w, status, body)` — sets `Content-Type: application/json`, writes status, encodes JSON.
  - `decodeJSON(w, r, dst)` — closes body, caps request size at `4 << 20` (4 MiB) via `http.MaxBytesReader`, returns `400 Bad Request` on decode error.
  - `errNotFound` sentinel error.
  - `notFoundOr(w, err, notFoundMsg)` — returns `false` if `err == nil`; writes `404` for `errNotFound` or `500` for other errors and returns `true`.

### 3. [`cloud/server/cors.go`](file:///Users/reza/capstonediabfoot/cloud/server/cors.go)

- `webOrigin()` ([L12-L14](file:///Users/reza/capstonediabfoot/cloud/server/cors.go#L12-L14)): trimmed `WEB_ORIGIN` env var.
- `corsMiddleware(next)` ([L19-L41](file:///Users/reza/capstonediabfoot/cloud/server/cors.go#L19-L41)): applies CORS headers for `*` or exact `Origin` match and handles `OPTIONS` preflight with `204 No Content`.

### 4. [`cloud/server/config.go`](file:///Users/reza/capstonediabfoot/cloud/server/config.go)

- `defaultThresholdsConfigJSON` ([L15-L22](file:///Users/reza/capstonediabfoot/cloud/server/config.go#L15-L22)): compiled constant holding the `v1` prompt thresholds:
  - `version`: `"v1"`
  - `thermal_delta_warning_c`: `2.2`
  - `thermal_persistence_count`: `3`
  - `thermal_cooldown_minutes`: `60`
  - `pressure_warning`: `2000`
  - `pressure_cooldown_minutes`: `30`
- `handleThresholdsConfig` ([L27-L31](file:///Users/reza/capstonediabfoot/cloud/server/config.go#L27-L31)): writes the JSON verbatim with `200 OK` (requires `s.auth` for consistency; payload is non-sensitive). The app caches it locally and falls back to bundled defaults when unreachable.

### 5. [`cloud/server/pairing.go`](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go)

- **Patient handlers** (`s.role("patient")`):
  - `handlePairingLink` ([L23-L33](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L23-L33)): decodes `{code}`, calls `db.LinkPairingCode`, returns `{linked: true, doctor_name}`. *(Note: errors other than `errNotFound`, such as already-used/expired code or already-linked patient, pass through `notFoundOr` and return HTTP `500`.)*
  - `handlePairingStatus` ([L35-L42](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L35-L42)): calls `db.PairingStatus`, returns `{linked, doctor_name?}`.
  - `handlePairingUnlink` ([L44-L50](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L44-L50)): calls `db.UnlinkDoctor`, returns `{linked: false}`.
- **Doctor handlers** (`s.role("doctor")`):
  - `handleCreatePairingCode` ([L59-L66](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L59-L66)): calls `db.CreatePairingCode`, returns `{code, expires_in_days: 30}`.
  - `handleListPatients` ([L74-L92](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L74-L92)): calls `db.DoctorPatients`, formats `linked_at` as RFC3339, returns `[]patientRow` (`patient_id`, `pseudo_id`, `linked_at`).
  - `handlePatientUploads` ([L94-L108](file:///Users/reza/capstonediabfoot/cloud/server/pairing.go#L94-L108)): reads `{patientId}` path param, calls `db.DoctorPatientUploads(ctx, doctorID, patientID, 100)`, returns `404` if not actively linked, otherwise returns JSON array of raw stored payloads (empty slice `[]` instead of `null` when none exist).

### 6. [`cloud/server/uploads.go`](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go)

- **`uploadEnvelope`** ([L14-L24](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go#L14-L24)): minimally parses only `schema_version`, `patient_id`, `generated_at`, and `batch.period.{start,end}` for indexing. The full raw body is stored untouched as `JSONB`.
- **`maxPayloadBytes`** ([L31](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go#L31)): `2 << 20` (2 MiB).
- **`handleUpload`** ([L33-L81](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go#L33-L81)):
  1. Requires non-empty `Idempotency-Key` header (`400` if missing).
  2. Reads body capped at 2 MiB (`413 Request Entity Too Large` if exceeded/unreadable).
  3. Unmarshals `uploadEnvelope` (`400` if invalid JSON or missing `schema_version`).
  4. Looks up `patient_profiles.pseudo_id` for the token owner. If `env.PatientID` is non-empty and matches neither `userIDFrom(r)` nor `pseudoID`, it **updates** `patient_profiles.pseudo_id` to `env.PatientID` ([L55-L60](file:///Users/reza/capstonediabfoot/cloud/server/uploads.go#L55-L60)). *(Note: the struct comment says "must match the token's owner", but the current implementation associates the alternative ID instead of rejecting.)*
  5. Parses `batch.period.start` and `batch.period.end` as RFC3339 (nullable if missing/invalid).
  6. Calls `db.InsertUpload` with `kind = "daily_batch"`.
  7. Returns `201 Created` with `{ "stored": inserted, "deduplicated": !inserted }` (both first upload and idempotent replay return `201`).

### 7. [`cloud/server/db.go`](file:///Users/reza/capstonediabfoot/cloud/server/db.go)

- **`DB` struct / `NewDB` / `Close`** ([L23-L38](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L23-L38)): wraps `*pgxpool.Pool`; `NewDB` pings on startup.
- **Sentinel errors** ([L17-L20](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L17-L20)): `errUserExists`, `errInvalidCredentials`.
- **Pairing code alphabet** ([L217](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L217)): `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (omits ambiguous `I`, `L`, `O`, `0`, `1`).

| Method | Lines | Behavior |
|---|---|---|
| `UpsertGoogleUser(ctx, sub, email, name)` | [L44-L59](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L44-L59) | CTE `INSERT INTO users ... ON CONFLICT (google_sub) DO UPDATE SET email = EXCLUDED.email`, left-joined with `patient_profiles` to return `(userID, role, pseudoID)`. |
| `RegisterUser(ctx, email, password, displayName)` | [L62-L86](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L62-L86) | Hashes password with bcrypt, inserts `'patient'` with `google_sub = "email:<lower>"`, maps duplicate-key errors to `errUserExists`, then reads trigger-created `pseudo_id`. |
| `AuthenticateEmailUser(ctx, email, password)` | [L89-L108](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L89-L108) | Looks up user by case-insensitive `email`, joins `patient_profiles`, verifies bcrypt hash; returns `errInvalidCredentials` on missing row, null/empty hash, or mismatch. |
| `LinkPairingCode(ctx, userID, code)` | [L114-L189](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L114-L189) | Runs in a transaction: checks user role is `'patient'`, locks code row with `FOR UPDATE`, verifies unused & unexpired, checks no active row exists in `doctor_patients`, upserts `doctor_patients` (`active = TRUE`), updates `patient_profiles.doctor_user_id`/`linked_at`, marks `pairing_codes.used_by`/`used_at`, returns doctor's `display_name`. |
| `PairingStatus(ctx, userID)` | [L191-L204](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L191-L204) | Queries active `doctor_patients` joined to `users` (`ORDER BY linked_at DESC LIMIT 1`). Returns `("", false, nil)` if none. |
| `UnlinkDoctor(ctx, userID)` | [L206-L215](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L206-L215) | Sets `doctor_patients.active = FALSE` for active rows and clears `patient_profiles.doctor_user_id = NULL`. |
| `CreatePairingCode(ctx, doctorID)` | [L220-L238](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L220-L238) | Generates an 8-char code via `crypto/rand` from `codeAlphabet`, retrying up to 5 times on unique collision. |
| `InsertUpload(ctx, patientID, idemKey, schemaVersion, kind, payload, from, to)` | [L244-L254](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L244-L254) | `INSERT INTO data_uploads ... ON CONFLICT (idempotency_key) DO NOTHING`. Returns `RowsAffected() == 1`. |
| `DoctorPatientUploads(ctx, doctorID, patientID, limit)` | [L258-L300](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L258-L300) | Verifies active link in `doctor_patients` (returns `errNotFound` if not), clamps `limit` (default `100` if `<= 0` or `> 365`), fetches `payload` ordered by `payload_from DESC NULLS LAST`, then inserts an `audit_log` row (`action = 'READ_PATIENT_UPLOADS'`, `detail = '{"via":"api"}'`). |
| `DoctorPatients(ctx, doctorID)` | [L303-L328](file:///Users/reza/capstonediabfoot/cloud/server/db.go#L303-L328) | Lists active patients for `doctorID` with `patient_id`, `pseudo_id`, and `linked_at` (no names or emails) ordered by `linked_at DESC`. |
