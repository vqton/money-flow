-- P0-P2 Master Data Hub extensions: partners, inv_items, accounts, bank_accounts, assets
ALTER TABLE partners ADD COLUMN partner_type TEXT NOT NULL DEFAULT 'CUSTOMER';
ALTER TABLE partners ADD COLUMN bank_account TEXT NOT NULL DEFAULT '';
ALTER TABLE partners ADD COLUMN credit_limit TEXT NOT NULL DEFAULT '0';
ALTER TABLE partners ADD COLUMN payment_term_days INTEGER NOT NULL DEFAULT 30;
ALTER TABLE partners ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;

ALTER TABLE inv_items ADD COLUMN item_type TEXT NOT NULL DEFAULT 'GOODS';
ALTER TABLE inv_items ADD COLUMN unit TEXT NOT NULL DEFAULT 'Cái';
ALTER TABLE inv_items ADD COLUMN vat_rate TEXT NOT NULL DEFAULT '10';
ALTER TABLE inv_items ADD COLUMN inventory_account TEXT NOT NULL DEFAULT '156';
ALTER TABLE inv_items ADD COLUMN revenue_account TEXT NOT NULL DEFAULT '511';
ALTER TABLE inv_items ADD COLUMN cogs_account TEXT NOT NULL DEFAULT '632';
ALTER TABLE inv_items ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;

ALTER TABLE accounts ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;

CREATE TABLE IF NOT EXISTS bank_accounts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    code TEXT NOT NULL,
    name TEXT NOT NULL,
    account_number TEXT NOT NULL DEFAULT '',
    bank_name TEXT NOT NULL DEFAULT '',
    branch TEXT NOT NULL DEFAULT '',
    currency TEXT NOT NULL DEFAULT 'VND',
    is_active INTEGER NOT NULL DEFAULT 1,
    UNIQUE(company_id, code)
);

CREATE TABLE IF NOT EXISTS assets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id TEXT NOT NULL,
    code TEXT NOT NULL,
    name TEXT NOT NULL,
    asset_type TEXT NOT NULL DEFAULT 'TSCD',
    original_cost TEXT NOT NULL DEFAULT '0',
    useful_life_months INTEGER NOT NULL DEFAULT 12,
    depreciation_account TEXT NOT NULL DEFAULT '214',
    expense_account TEXT NOT NULL DEFAULT '642',
    is_active INTEGER NOT NULL DEFAULT 1,
    UNIQUE(company_id, code)
);
