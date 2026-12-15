-- Extend company_settings with Vietnam statutory legal entity, signatory, and inventory control fields
ALTER TABLE company_settings ADD COLUMN company_name TEXT NOT NULL DEFAULT '';
ALTER TABLE company_settings ADD COLUMN director_name TEXT NOT NULL DEFAULT '';
ALTER TABLE company_settings ADD COLUMN chief_accountant_name TEXT NOT NULL DEFAULT '';
ALTER TABLE company_settings ADD COLUMN allow_negative_inventory INTEGER NOT NULL DEFAULT 0;
