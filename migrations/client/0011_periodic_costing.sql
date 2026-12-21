-- Client Accounting Plane (PostgreSQL) — Wave 10.11 Periodic Weighted-Average Costing Runs

CREATE TABLE IF NOT EXISTS inventory_cost_recalculations (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    run_no INT NOT NULL,
    voucher_id BIGINT NULL REFERENCES vouchers(id),
    total_cogs_delta NUMERIC(18,4) NOT NULL DEFAULT 0.0000,
    input_hash VARCHAR(64) NOT NULL,
    actor_user_id BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code, run_no)
);

CREATE INDEX IF NOT EXISTS idx_inv_recalc_company_period
    ON inventory_cost_recalculations (company_id, period_code, run_no DESC);

CREATE TABLE IF NOT EXISTS inventory_cost_recalculation_items (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    recalculation_id BIGINT NOT NULL REFERENCES inventory_cost_recalculations(id),
    company_id VARCHAR(20) NOT NULL,
    period_code VARCHAR(16) NOT NULL,
    item_id BIGINT NOT NULL,
    opening_qty NUMERIC(18,4) NOT NULL,
    opening_value NUMERIC(18,4) NOT NULL,
    receipt_qty NUMERIC(18,4) NOT NULL,
    receipt_value NUMERIC(18,4) NOT NULL,
    return_qty NUMERIC(18,4) NOT NULL,
    return_value NUMERIC(18,4) NOT NULL,
    issue_qty NUMERIC(18,4) NOT NULL,
    provisional_issue_value NUMERIC(18,4) NOT NULL,
    revalued_issue_value NUMERIC(18,4) NOT NULL,
    prior_adjustment_delta NUMERIC(18,4) NOT NULL,
    delta_cogs NUMERIC(18,4) NOT NULL,
    weighted_avg_cost NUMERIC(18,4) NOT NULL,
    ending_qty NUMERIC(18,4) NOT NULL,
    ending_value NUMERIC(18,4) NOT NULL,
    UNIQUE (recalculation_id, item_id)
);

CREATE INDEX IF NOT EXISTS idx_inv_recalc_items_company_period_item
    ON inventory_cost_recalculation_items (company_id, period_code, item_id);
