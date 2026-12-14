-- P6 TAX & PAY Core (`SPEC-TAX-001`, `SPEC-PAY-001`)

CREATE TABLE IF NOT EXISTS tax_returns (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    period_ym TEXT NOT NULL,
    tax_type TEXT NOT NULL CHECK (tax_type IN ('VAT', 'CIT')),
    taxable_amount TEXT NOT NULL,
    tax_payable TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'READY_TO_SIGN', 'FILED')),
    UNIQUE (company_id, period_ym, tax_type)
);

CREATE TABLE IF NOT EXISTS pay_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    period_ym TEXT NOT NULL,
    gross_total TEXT NOT NULL,
    employee_ins_total TEXT NOT NULL,
    employer_ins_total TEXT NOT NULL,
    pit_total TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'POSTED')),
    UNIQUE (company_id, period_ym)
);
