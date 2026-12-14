//! Cold-start E2E gate: regime templates (`TT99` vs `TT133`) and bootstrap endpoints.

use domain::regime::{coa_template, tax_rates_template};

#[test]
fn regime_templates_seed_distinct_coa_and_tax_rates() {
    let tt99 = coa_template("TT99");
    let tt133 = coa_template("TT133");

    assert!(tt99.iter().any(|a| a.code == "621"));
    assert!(tt99.iter().any(|a| a.code == "641"));

    assert!(tt133.iter().any(|a| a.code == "154"));
    assert!(tt133.iter().any(|a| a.code == "6421"));
    assert!(!tt133.iter().any(|a| a.code == "621"));

    let taxes = tax_rates_template();
    assert!(taxes.iter().any(|t| t.code == "VAT10" && t.rate == "0.10"));
    assert!(taxes.iter().any(|t| t.code == "VAT8" && t.rate == "0.08"));
}
