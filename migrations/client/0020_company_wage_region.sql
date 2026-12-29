-- Client DB: Store statutory minimum wage region (1..4) on company_profile for BHTN cap calculation

ALTER TABLE company_profile
    ADD COLUMN IF NOT EXISTS wage_region SMALLINT NOT NULL DEFAULT 1
    CHECK (wage_region BETWEEN 1 AND 4);
