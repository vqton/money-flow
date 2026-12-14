# SPEC-FE-002: UI Shell & Keyboard-First Voucher Grid

**Status:** `Draft` | **Module:** `FE` (`frontend/`) | **Phase:** `P1` / `P3` | **RBAC Matrix:** [SPEC-FND-002.md](SPEC-FND-002.md)

## 1. Application Shell
- **Sidebar:** Collapsible navigation grouped by MISA/FAO 5-step flow (`Practice`, `Setup`, `GL`, `Cash`, `AP/AR`, `INV/FA/COST`, `Tax/Pay`, `Reports`, `Close`).
- **Company Switcher:** Switching `company_id` clears in-memory query cache, closes current `idb` handle, opens `mf_offline_{user_id}_{new_company_id}`, and warns if current company has unsaved form edits.
- **Sync Badge:** `ONLINE` (green), `OFFLINE` (amber), `SYNCING` (blue), `CONFLICT (N)` (red).
- **Role-Based Visibility:** Driven by `Role` from `SPEC-FND-002.md` (`SystemAdmin` sees `/admin` only; `JuniorDataEntry` sees `Save Draft` only, `Post`/`Void` hidden; `Auditor`/`FirmOwner` read-only).
- **Period & Status Indicators:** Persistent `PERIOD LOCKED` badge on closed `YYYY-MM` periods; `FINALIZED` / `POSTED` / `VOIDED` pill on vouchers.
- **Session Timeout:** On `401` or `session_ttl` expiry, clear `session_token` + `CryptoKey`, keep encrypted `idb` drafts, redirect to `/login`.

---

## 2. Keyboard-First Voucher Entry Grid
- **Columns (Tab / Enter order):** `Line #` -> `Account Code` (lookup) -> `Counterparty` -> `Description` -> `Debit (VND)` -> `Credit (VND)`.
- **Shortcuts (IME-Safe):**
  - **Rule:** Never trigger grid shortcuts when `event.isComposing === true` or `event.keyCode === 229` (protects Vietnamese **Telex** / **VNI** IME composition).
  - `Ctrl+Enter`: Post voucher (if role allowed & balanced).
  - `Ctrl+S`: Save draft.
  - `Alt+N`: Add new line.
  - `Alt+D`: Delete focused line (if `> 2` lines or draft).
  - `Alt+C`: Copy previous line.
  - `Ctrl+Z`: Undo last cell/line edit.
- **Account Lookup:** Filter COA by `code` or `name` limited to accounts active on `voucher_date`.
- **Live Totals:** Footer shows `Total Debit`, `Total Credit`, and `Difference` (`Debit - Credit`); `Post` button disabled when `Difference != 0` or `Total == 0`.
- **Validation & Focus:** On `422` server error, highlight failing cell by `field_path`, announce via `aria-live`, and move focus to first invalid cell.

---

## 3. Number & Date Formats (VND)
- **VND Amounts:** Integer only, no decimals (`1,000,000` display; strip `,`, `.`, spaces, `VND` on paste).
- **Dates:** Display `DD/MM/YYYY`; send `YYYY-MM-DD` to API. `voucher_date` determines FX rate and COA account validity.

---

## 4. Bilingual Labels (VI / EN)
> **Rule:** Account names come from COA data (`accounts.name`), **never** from static i18n translation files.

| Key | Vietnamese (`vi`) | English (`en`) | Source |
|---|---|---|---|
| `voucher.debit` | `Nợ` | `Debit` | `Circular 99/2025` (`unverified` page) |
| `voucher.credit` | `Có` | `Credit` | `Circular 99/2025` (`unverified` page) |
| `voucher.post` | `Ghi sổ` | `Post` | `SPEC-GL-001` |
| `voucher.void` | `Hủy chứng từ` | `Void` | `SPEC-GL-001` |
| `period.locked` | `Đã khóa kỳ` | `Period Locked` | `SPEC-GL-001` |

---

## 5. Accessibility & Layout
- **Focus & ARIA:** Logical `tabindex`, `role="grid"`, `aria-live="assertive"` error banner.
- **Responsive:** Desktop (`>= 1280px`) shows full sidebar + 6-column grid; Laptop (`< 1280px`) auto-collapses sidebar to icon rail.

---

## 6. Wireframe (ASCII)
```text
+-----------------------------------------------------------------------+
| [Company: ABC Co v]  [ONLINE]  [Period: 2026-12 OPEN]   [ChiefAcct]   |
+-------------+---------------------------------------------------------+
| Sidebar     | Voucher: DRAFT-LOCAL-a1b2   Date: [14/12/2026]          |
| - Practice  | +----+---------+--------+------+--------+--------+      |
| - Setup     | | #  | Account | Party  | Desc | Debit  | Credit |      |
| - GL        | +----+---------+--------+------+--------+--------+      |
| - Cash      | | 1  | 1111    | -      | Thu  | 500000 |      0 |      |
| - AP / AR   | | 2  | 131     | KH-01  | Thu  |      0 | 500000 |      |
| - Close     | +----+---------+--------+------+--------+--------+      |
|             | Total Debit: 500,000 | Credit: 500,000 | Diff: 0        |
|             | [Save Draft (Ctrl+S)]  [Post (Ctrl+Enter)]              |
+-------------+---------------------------------------------------------+
```

---

## 7. Acceptance Tests (Given / When / Then)
1. **`BR-GL-001` (Unbalanced):** Given `Debit = 100, Credit = 0`, When user presses `Ctrl+Enter`, Then `Post` is blocked and `Difference = 100` is highlighted.
2. **`BR-GL-002` (IME Guard):** Given user is composing Vietnamese Telex (`isComposing === true`), When user presses `Enter` or `D`, Then grid shortcut does not fire.
3. **`BR-FND-002` (RBAC):** Given `JuniorDataEntry` role, When voucher grid renders, Then `Post` and `Void` actions are hidden.
4. **`BR-GL-003` (Closed Period):** Given `2026-11` is `PERIOD LOCKED`, When user attempts to post in `2026-11`, Then `422 PERIOD_CLOSED` banner is announced.
