# SPEC-FE-001: PWA & Offline Sync

**Status:** `Draft` | **Module:** `FE` (`frontend/`) | **Phase:** `P1` / `P8` | **Server Sync Spec:** [SPEC-SYNC-001.md](SPEC-SYNC-001.md)

## Assumptions
- `A-FE-01`: Server is the single source of truth; official voucher numbers are assigned only on server `POST` (`DEC-02`).
- `A-FE-02`: Maximum offline draft retention is `7 days` (Owner Decision `#6`).
- `A-FE-03`: Multi-user offline conflicts use optimistic `version` check + explicit `CONFLICT` state (Owner Decision `#8`).

---

## 1. Secure Context & On-Premise Deployment (`OQ-FE-01`)
Service Workers, `WebCrypto`, and `navigator.storage.persist()` require a **Secure Context** (`https://` or `http://localhost`). Plain `http://<LAN-IP>` is **not** a secure context.

| Option | Deployment Model | Effect on Installation | Effect on `AQ-03` (LAN Exposure) |
|---|---|---|---|
| **A** | Localhost-only (`http://127.0.0.1:3000` or Tauri 2) | Zero cert setup; single-machine only | LAN exposure stays `OFF` |
| **B** | Internal CA + LAN DNS name (`https://mf.internal`) | Requires installing root CA on each client PC | Allows controlled LAN access with TLS |
| **C** | Self-signed cert per host | Browser security warnings on every client | Weak UX; not recommended |

> **Open Question `OQ-FE-01`:** Choose Option A, B, or C for on-premise secure context.

---

## 2. `vite-plugin-pwa` Configuration (`OQ-FE-02`)
- **Strategy:** `injectManifest` (custom `src/sw.ts` for explicit control over update prompt when Outbox is non-empty).
- **Precache:** Static app shell only (`index.html`, JS/CSS bundles, fonts, icons). **Never** cache `/api/*` responses in Service Worker CacheStorage.
- **Update Flow:**
  - If Outbox is **empty**: prompt user or `skipWaiting()` + reload.
  - If Outbox is **non-empty**: defer `SKIP_WAITING` until Outbox drains (`0` pending), preventing schema/SW mismatch mid-sync.
- **Proposed `vite.config.ts` keys:**
```ts
VitePWA({
  strategies: 'injectManifest',
  srcDir: 'src',
  filename: 'sw.ts',
  registerType: 'prompt',
  workbox: {
    globPatterns: ['**/*.{js,css,html,ico,png,svg,woff2}'],
    navigateFallback: '/index.html',
    navigateFallbackDenylist: [/^\/api\//],
  },
})
```

> **Open Question `OQ-FE-02`:** Confirm `registerType: 'prompt'` (defer reload when Outbox non-empty) vs `autoUpdate`.

---

## 3. Storage Persistence (`POC-10`)
- On login, call `navigator.storage.persist()` and `navigator.storage.estimate()`.
- **If `persist() === false`:** Show persistent warning banner (*"Browser may evict offline drafts under disk pressure; sync before closing"*).
- **If `usage / quota >= 0.85`:** Block new offline attachments, warn user to sync/clear old cached reports.
- **Browser Matrix:**
  - Chrome / Edge (Chromium): `unverified` (to be verified in `POC-10` on Windows 10).
  - Firefox: `unverified`.
  - Safari: `unverified`.

---

## 4. Encrypted Drafts (`idb` + `WebCrypto`) (`OQ-FE-03`)
- **Database Naming:** `mf_offline_{user_id}_{company_id}` (isolated per user and client company), `version = 1`.
- **Object Stores:**
  - `drafts` (`keyPath: 'local_id'`, indexes: `by_updated_at`, `by_entity_type`)
  - `outbox` (`keyPath: 'command_id'`, indexes: `by_created_at`, `by_status`)
  - `meta` (`keyPath: 'key'`) — stores PBKDF2 salt, `restore_epoch`, last sync cursor.
- **Encryption:**
  - Algorithm: `AES-GCM` (256-bit key, fresh random 96-bit `iv` per write, stored alongside ciphertext; **never** reuse IV).
  - Key Derivation: `PBKDF2` (SHA-256, `310,000` iterations, random 16-byte salt) from user passphrase -> non-extractable `CryptoKey` held in memory only.
  - Encrypted fields: `payload_ciphertext`, `iv`; metadata (`command_id`, `created_at`, `status`) remains plaintext for queue ordering.
- **Lifecycle:**
  - **Logout:** Clear `CryptoKey` from memory and clear `session_token`; keep encrypted `drafts` / `outbox` on disk.
  - **Shared Computer:** Require explicit *"Forget this device"* action to `indexedDB.deleteDatabase(...)`.
  - **Forgotten Passphrase:** Encrypted local drafts cannot be recovered; user must reset local store and re-sync from server.
- **Threat Model Limits:** Does **not** protect against XSS, malicious browser extensions, or OS-level root/admin memory inspection. Not tamper-proof.

> **Open Question `OQ-FE-03`:** Confirm passphrase-derived `PBKDF2` non-extractable `CryptoKey` vs session-key-wrapped local key.

---

## 5. Outbox & Inbox Sync Queue
- **Record Format:** `{ command_id, company_id, actor_user_id, entity_type, entity_id, expected_version, payload_ciphertext, iv, created_at, retry_count, status }`.
- **Ordering & Backoff:** FIFO per `(company_id, entity_id)`; exponential backoff (`1s, 2s, 4s, 8s, max 60s`).
- **Limits:** Max age `7 days` (`#6`); max queue `500` commands or `50 MB`.
- **Conflict Rules (Server-Authoritative):**
  - Period locked/reopened meanwhile -> `REJECTED` (`PERIOD_CLOSED`).
  - Backdate guard / invalid account on date -> `REJECTED` (`INVALID_VOUCHER`).
  - Duplicate e-invoice -> `REJECTED` (`CONFLICT`).
  - Role revoked / user offboarded -> `403` (`FORBIDDEN`), halt queue.
  - Regime change -> `REJECTED` (`CONFLICT`).
- **Offline Voucher Numbering (`DEC-02`):** Offline drafts display `DRAFT-LOCAL-<short_id>`; official gapless number is assigned only when posted online on server.
- **Allowed Offline:** Create/edit/delete local drafts (`DEC-02`), read cached COA/master data, read cached reports.
- **Disallowed Offline:** `POST` voucher, `VOID` voucher, `E-Invoice` issuance (`SPEC-EINV-001`), period close/reopen.

---

## 6. Observability
- **UI States:** `OFFLINE`, `SYNCING`, `CONFLICT (N)`, `FAILED`.
- **Sync Log:** Last `100` sync attempts (`timestamp`, `command_id`, `http_status`, `error_code`) exportable as JSON for support.

---

## 7. Test Plan (Given / When / Then)
1. **Offline Create:** Given offline mode, When user saves draft voucher, Then encrypted record is stored in `drafts` + `outbox` with `DRAFT-LOCAL-*` id.
2. **Reconnect:** Given non-empty `outbox`, When network returns, Then FIFO sync sends `command_id` and marks `ACCEPTED`.
3. **Conflict (`409`):** Given stale `expected_version`, When server returns `409`, Then item moves to `CONFLICT` and UI prompts resolution.
4. **Expired Session (`401`):** Given expired token, When sync gets `401`, Then token is cleared, encrypted `outbox` is kept, user redirected to `/login`, and sync resumes after login.
5. **Storage Denied:** Given `persist() === false`, When user logs in, Then warning banner is shown.
6. **Quota Exceeded:** Given `usage/quota >= 0.85`, When user attaches file offline, Then action is blocked with warning.
7. **SW Update:** Given new SW available and non-empty `outbox`, When SW installs, Then reload is deferred until `outbox` is empty.
8. **Logout:** Given non-empty `outbox`, When user logs out, Then `CryptoKey` and token are cleared while encrypted `outbox` remains.
