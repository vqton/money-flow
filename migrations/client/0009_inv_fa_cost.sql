-- P5 INV, FA, COST Core (`SPEC-INV-001`, `SPEC-FA-001`, `SPEC-COST-001`)

CREATE TABLE IF NOT EXISTS inv_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    sku TEXT NOT NULL,
    name TEXT NOT NULL,
    costing_method TEXT NOT NULL DEFAULT 'WEIGHTED_AVG_MONTHLY'
        CHECK (costing_method IN ('FIFO', 'WEIGHTED_AVG_PERPETUAL', 'WEIGHTED_AVG_MONTHLY', 'SPECIFIC_ID')),
    active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    UNIQUE (company_id, sku)
);

CREATE TABLE IF NOT EXISTS fa_assets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    asset_code TEXT NOT NULL,
    name TEXT NOT NULL,
    cost TEXT NOT NULL,
    useful_life_months INTEGER NOT NULL CHECK (useful_life_months > 0),
    is_passenger_car_under_9_seats INTEGER NOT NULL DEFAULT 0 CHECK (is_passenger_car_under_9_seats IN (0, 1)),
    status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'DISPOSED')),
    UNIQUE (company_id, asset_code)
);

CREATE TABLE IF NOT EXISTS cost_pools (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    period_ym TEXT NOT NULL,
    opening_wip_154 TEXT NOT NULL DEFAULT '0',
    direct_material_621 TEXT NOT NULL DEFAULT '0',
    direct_labor_622 TEXT NOT NULL DEFAULT '0',
    overhead_627 TEXT NOT NULL DEFAULT '0',
    closing_wip_154 TEXT NOT NULL DEFAULT '0',
    UNIQUE (company_id, period_ym)
);
