-- P7 CLOSE & PRACTICE Core (`SPEC-CLOSE-001`, `SPEC-PRAC-001`)

CREATE TABLE IF NOT EXISTS close_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    period_ym TEXT NOT NULL,
    total_revenue TEXT NOT NULL,
    total_expense TEXT NOT NULL,
    net_profit_421 TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'CLOSED' CHECK (status IN ('CLOSED')),
    UNIQUE (company_id, period_ym)
);

CREATE TABLE IF NOT EXISTS practice_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    title TEXT NOT NULL,
    aml_flagged INTEGER NOT NULL DEFAULT 0 CHECK (aml_flagged IN (0, 1)),
    status TEXT NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'IN_PROGRESS', 'DONE'))
);
