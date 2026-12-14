-- Add Vietnamese Enterprise Registration Certificate (ERC / Giay phep kinh doanh) fields
ALTER TABLE company_settings ADD COLUMN tax_code TEXT NOT NULL DEFAULT '';
ALTER TABLE company_settings ADD COLUMN address TEXT NOT NULL DEFAULT '';
ALTER TABLE company_settings ADD COLUMN legal_representative TEXT NOT NULL DEFAULT '';
ALTER TABLE company_settings ADD COLUMN legal_form TEXT NOT NULL DEFAULT 'TNHH';
ALTER TABLE company_settings ADD COLUMN charter_capital TEXT NOT NULL DEFAULT '0';
ALTER TABLE company_settings ADD COLUMN registration_date TEXT NOT NULL DEFAULT '';
