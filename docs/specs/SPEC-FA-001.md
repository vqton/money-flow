# SPEC-FA-001: Fixed Assets & Depreciation (`P5`)

**Status:** `Approved` | **Module:** `FA` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P5` | **BRD:** [08-module-fa.md](../brd/08-module-fa.md)

## 1. Scope
- **Fixed Asset Register (`211`/`213`/`214`):** `cost`, `useful_life_months`, `is_passenger_car_under_9_seats`.
- **1.6B VND Car Cap (`INV-FA-01`, `TT 45/2013`):** For passenger cars under 9 seats (non-transport business), tax-deductible depreciable basis is capped at `1,600,000,000 VND`.
- **Straight-Line Depreciation:** `monthly_dep = depreciable_basis / useful_life_months` (`Decimal`, rounded half-up to 0).
