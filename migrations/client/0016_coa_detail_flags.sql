-- Add theo doi chi tiet (sub-ledger tracking) flags to Chart of Accounts
ALTER TABLE accounts ADD COLUMN track_partner INTEGER NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN track_bank INTEGER NOT NULL DEFAULT 0;
ALTER TABLE accounts ADD COLUMN track_item INTEGER NOT NULL DEFAULT 0;
