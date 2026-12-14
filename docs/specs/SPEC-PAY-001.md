# SPEC-PAY-001: Payroll (`BHXH 41/2024` + `PIT 109/2025`) (`P6`)

**Status:** `Approved` | **Module:** `PAY` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P6` | **BRD:** [09-module-pay.md](../brd/09-module-pay.md)

## 1. Scope
- **Social/Health/Unemployment Insurance (`BHXH 41/2024`):** Employee `10.5%` (`8%` SI + `1.5%` HI + `1%` UI), Employer `21.5%` (`17.5%` SI + `3%` HI + `1%` UI).
- **PIT (`109/2025`):** Progressive tax on `taxable_income = gross - employee_insurance - personal_deduction - dependent_deductions`.
