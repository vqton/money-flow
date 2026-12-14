# POC-10: `navigator.storage.persist()` Verification Procedure

**Status:** `Pending Manual Run` | **Target:** Windows 10 (Chrome & Edge)

## Procedure
1. Serve `frontend/` over `http://localhost:5173` (and `https://<local-ip>` if testing LAN CA).
2. Open DevTools Console and run:
   ```js
   await navigator.storage.persist();
   await navigator.storage.estimate();
   ```
3. Verify `persisted === true` and `quota > 0`.
4. Create an encrypted draft in `idb`, close browser completely, reopen, and verify draft survives.

## Results Matrix (Fill After Run)
| Browser | Origin | `persist()` Result | `quota` (MB) | Survives Restart |
|---|---|---|---|---|
| Chrome (Win10) | `http://localhost` | | | |
| Edge (Win10) | `http://localhost` | | | |
| Chrome (Win10) | `https://<lan-host>` | | | |
| Edge (Win10) | `https://<lan-host>` | | | |
