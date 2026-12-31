-- 035-fa-hub-upgrade: Per-asset monthly depreciation schedule lines (append-only)

CREATE TABLE IF NOT EXISTS asset_depreciation_lines (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    company_id VARCHAR(20) NOT NULL,
    run_id BIGINT NOT NULL REFERENCES asset_depreciation_runs(id),
    asset_id BIGINT NOT NULL REFERENCES fixed_assets(id),
    period_code VARCHAR(16) NOT NULL,
    expense_account VARCHAR(32) NOT NULL,
    opening_accumulated NUMERIC(18,4) NOT NULL CHECK (opening_accumulated >= 0),
    depreciation_amount NUMERIC(18,4) NOT NULL CHECK (depreciation_amount >= 0),
    closing_accumulated NUMERIC(18,4) NOT NULL CHECK (closing_accumulated >= opening_accumulated),
    remaining_nbv NUMERIC(18,4) NOT NULL CHECK (remaining_nbv >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (company_id, period_code, asset_id)
);

DROP TRIGGER IF EXISTS trg_asset_dep_lines_immutable ON asset_depreciation_lines;
CREATE TRIGGER trg_asset_dep_lines_immutable
    BEFORE UPDATE OR DELETE ON asset_depreciation_lines
    FOR EACH ROW EXECUTE FUNCTION fn_deny_run_mutation();
