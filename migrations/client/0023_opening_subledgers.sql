-- Sub-ledger opening balances (Layer 3 cutover)
CREATE TABLE IF NOT EXISTS opening_partner_balances (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    partner_code TEXT NOT NULL,
    account_code TEXT NOT NULL,
    debit TEXT NOT NULL DEFAULT '0',
    credit TEXT NOT NULL DEFAULT '0',
    cutover_date TEXT NOT NULL,
    UNIQUE(company_id, partner_code, account_code)
);

CREATE TABLE IF NOT EXISTS opening_inventory_balances (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    item_sku TEXT NOT NULL,
    account_code TEXT NOT NULL,
    quantity TEXT NOT NULL DEFAULT '0',
    unit_cost TEXT NOT NULL DEFAULT '0',
    total_value TEXT NOT NULL DEFAULT '0',
    cutover_date TEXT NOT NULL,
    UNIQUE(company_id, item_sku, account_code)
);

CREATE TABLE IF NOT EXISTS opening_bank_balances (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    bank_code TEXT NOT NULL,
    account_code TEXT NOT NULL,
    debit TEXT NOT NULL DEFAULT '0',
    credit TEXT NOT NULL DEFAULT '0',
    cutover_date TEXT NOT NULL,
    UNIQUE(company_id, bank_code, account_code)
);
