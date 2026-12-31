# API Contracts: Fixed Assets Hub Upgrade (`035-fa-hub-upgrade`)

## 1. `POST /api/v1/assets/fixed-assets` (Extended)
- **Request**:
  ```json
  {
    "code": "TS001",
    "name": "Xe tải Isuzu",
    "asset_account": "211",
    "accum_account": "214",
    "expense_account": "642",
    "original_cost": "120000000.0000",
    "opening_accumulated_depreciation": "40000000.0000",
    "useful_life_months": 24,
    "start_date": "2026-01-01"
  }
  ```
- **Responses**:
  - `201 Created`: `FixedAssetDto` with `accumulated_depreciation = "40000000.0000"`, `remaining_nbv = "80000000.0000"`.
  - `422 Unprocessable Entity`: `opening_accumulated_depreciation < 0` or `> original_cost`, or duplicate `code`.

## 2. `GET /api/v1/assets/fixed-assets/{id}` (New)
- **Responses**:
  - `200 OK`: `FixedAssetDetailDto` (`{ asset, depreciation_history, disposal }`).
  - `404 Not Found`: unknown asset ID for active company.

## 3. `PATCH /api/v1/assets/fixed-assets/{id}` (New)
- **Request** (at least one field required):
  ```json
  {
    "name": "Xe tải Isuzu 2.5T",
    "expense_account": "641",
    "is_active": true
  }
  ```
- **Responses**:
  - `200 OK`: updated `FixedAssetDto` (and atomic `audit_logs` `UPDATE_FIXED_ASSET`).
  - `404 Not Found`: unknown asset ID.
  - `422 Unprocessable Entity`: empty payload, blank name/account, or asset already disposed (`ASSET_ALREADY_DISPOSED`).

## 4. `GET /api/v1/assets/depreciation-schedule?period_code=YYYY-MM` (New)
- **Responses**:
  - `200 OK`: `Vec<DepreciationScheduleLineDto>` ordered by `asset_code ASC` (if `period_code` omitted, returns all lines ordered by `period_code DESC, asset_code ASC`).
  - `401 Unauthorized`: unauthenticated.
