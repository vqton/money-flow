# Wave 4 Implementation Plan: P1 Operational Completeness

**Goal:** Implement P1 operational, audit, document, and profile screens (`AUTH-002`, `FIRM-OPS-001`, `FIRM-AUD-001`, `ACC-DOC-001`, `ACC-AUD-001`) in `frontend/`.

## Tasks

1. **Profile & Password (`AUTH-002`)**
   - `ProfilePage.tsx`: Display user profile + change password form.
2. **Firm Operations & Audit (`FIRM-OPS-001`, `FIRM-AUD-001`)**
   - `DbHealthPage.tsx`: Database connection health & backup/restore triggers.
   - `FirmAuditPage.tsx`: Firm-level audit log table with date/action filters.
3. **Client Documents & Audit (`ACC-DOC-001`, `ACC-AUD-001`)**
   - `DocumentRepositoryPage.tsx`: Supporting document list & upload trigger.
   - `ClientAuditPage.tsx`: Client-level audit trail table.
4. **Navigation & Verification**
   - Wire into `AppShell.tsx` and `WorkspacePage.tsx`.
   - Run `npm test` and `npm run build` + `/requesting-code-review`.
