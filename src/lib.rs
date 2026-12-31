//! `accounting` — Unified Modular Monolith for Vietnamese Accounting Service Providers.

pub mod accounting_core;
pub mod assets;
pub mod config;
pub mod error;
pub mod firm;
pub mod industries;
pub mod ops;
pub mod payroll;
pub mod reporting;
pub mod trading;
pub mod treasury;

use actix_web::{HttpResponse, Responder, get};
use serde::Serialize;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

/// Health check endpoint for on-premises operational monitoring.
#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "ok",
        service: "accounting",
    })
}

/// Intentionally public/unauthenticated static HTML landing page on `/` (exposes no DB or session data)
/// so visiting the API port directly shows a helpful UI link instead of 404.
#[get("/")]
pub async fn root_landing() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(
            "<!doctype html><html lang=\"vi\"><head><meta charset=\"utf-8\"><title>MoneyFlow API</title></head>\
             <body style=\"font-family:system-ui,sans-serif;padding:2rem;line-height:1.6\">\
             <h2>MoneyFlow Accounting API (<code>accounting</code>)</h2>\
             <p>Backend đang hoạt động. Vui lòng mở giao diện web tại: \
             <a href=\"http://localhost:5173/\">http://localhost:5173/</a></p>\
             </body></html>",
        )
}

/// Configures all Firm Control Plane HTTP routes.
pub fn configure_routes(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.service(root_landing)
        .service(health)
        .service(firm::auth::login)
        .service(firm::auth::logout)
        .service(firm::auth::me)
        .service(firm::registry::register_client)
        .service(firm::registry::list_clients)
        .service(firm::registry::switch_client)
        .service(firm::onboarding::provision_client)
        .service(firm::onboarding::activate_client)
        .service(firm::users_settings::list_firm_users)
        .service(firm::users_settings::create_firm_user)
        .service(firm::users_settings::update_firm_user)
        .service(firm::users_settings::get_firm_settings)
        .service(firm::users_settings::update_firm_settings)
        .service(firm::policy_params::list_policy_params)
        .service(firm::policy_params::create_policy_param)
        .service(accounting_core::foundation::get_company_profile)
        .service(accounting_core::foundation::list_accounts)
        .service(accounting_core::foundation::upsert_account)
        .service(accounting_core::foundation::patch_account)
        .service(accounting_core::foundation::delete_account)
        .service(accounting_core::foundation::seed_accounts)
        .service(accounting_core::books::post_opening_balances)
        .service(accounting_core::books::get_opening_balances)
        .service(accounting_core::books::get_general_ledger)
        .service(accounting_core::foundation::list_periods)
        .service(accounting_core::foundation::create_period)
        .service(accounting_core::period_closing::get_period_health_check)
        .service(accounting_core::closing_entries::post_closing_entries)
        .service(accounting_core::closing_entries::post_vat_netting)
        .service(accounting_core::closing_entries::close_fiscal_year)
        .service(accounting_core::foundation::close_period)
        .service(accounting_core::foundation::reopen_period)
        .service(accounting_core::fx::list_exchange_rates)
        .service(accounting_core::fx::upsert_exchange_rate)
        .service(accounting_core::fx::revalue_period_fx)
        .service(accounting_core::vcb_fx::fetch_vcb_exchange_rates)
        .service(accounting_core::vouchers::post_voucher)
        .service(accounting_core::vouchers::void_voucher)
        .service(accounting_core::vouchers::adjust_voucher)
        .service(accounting_core::vouchers::list_vouchers)
        .service(accounting_core::voucher_detail::get_voucher_detail)
        .service(accounting_core::vouchers::trial_balance)
        .service(treasury::create_customer)
        .service(treasury::list_customers)
        .service(treasury::update_customer)
        .service(treasury::create_supplier)
        .service(treasury::list_suppliers)
        .service(treasury::update_supplier)
        .service(treasury::create_bank_account)
        .service(treasury::list_bank_accounts)
        .service(treasury::ar_ap_reconciliation)
        .service(treasury::ar_ap_summary)
        .service(treasury::allocation::list_open_invoices)
        .service(treasury::allocation::ar_ap_aging)
        .service(treasury::clearing::list_unapplied_credits)
        .service(treasury::clearing::clear_debt)
        .service(treasury::record_customer_receipt)
        .service(treasury::record_supplier_payment)
        .service(treasury::list_cash_transactions)
        .service(treasury::cash_hub::post_cash_transfer)
        .service(treasury::cash_hub::cash_overview)
        .service(treasury::cash_hub::cash_book)
        .service(treasury::list_uoms)
        .service(treasury::create_uom)
        .service(treasury::update_uom)
        .service(treasury::list_departments)
        .service(treasury::create_department)
        .service(treasury::list_employees)
        .service(treasury::create_employee)
        .service(treasury::post_direct_cash_transaction)
        .service(trading::create_warehouse)
        .service(trading::list_warehouses)
        .service(trading::create_item)
        .service(trading::list_items)
        .service(trading::post_goods_receipt)
        .service(trading::post_goods_issue)
        .service(trading::post_trading_purchase)
        .service(trading::purchase_invoice::post_purchase_invoice)
        .service(trading::service_purchases::post_service_purchase)
        .service(trading::list_trading_purchases)
        .service(trading::list_returnable_receipts)
        .service(trading::post_purchase_return)
        .service(trading::post_trading_sale)
        .service(trading::sale_invoice::post_sale_invoice)
        .service(trading::sales_return::post_sales_return)
        .service(trading::service_sales::post_service_sale)
        .service(trading::einvoice_xml::parse_einvoice)
        .service(trading::list_trading_sales)
        .service(trading::list_inventory_movements)
        .service(trading::inventory_ops::list_inventory_balances)
        .service(trading::inventory_ops::post_inventory_voucher)
        .service(trading::post_warehouse_transfer)
        .service(trading::recalculate_period_cost)
        .service(trading::inventory_reconciliation)
        .service(reporting::vat_summary)
        .service(reporting::tax_ledger::vat_ledger)
        .service(reporting::tax_ledger::post_cit_provision)
        .service(reporting::htkk_xml::export_htkk_vat_01gtgt)
        .service(reporting::htkk_xml::export_htkk_bctc)
        .service(reporting::tax_finalization::export_htkk_cit_03tndn)
        .service(reporting::tax_finalization::export_htkk_pit_05qtt)
        .service(reporting::excel_export::export_statutory_excel)
        .service(reporting::income_statement)
        .service(reporting::b01_dn::balance_sheet)
        .service(reporting::cash_flow::cash_flow_statement)
        .service(reporting::financial_notes::financial_notes)
        .service(reporting::dashboard_kpis)
        .service(assets::list_fixed_assets)
        .service(assets::create_fixed_asset)
        .service(assets::get_fixed_asset_detail)
        .service(assets::update_fixed_asset)
        .service(assets::depreciate_period)
        .service(assets::list_depreciation_schedule)
        .service(assets::disposal::dispose_fixed_asset)
        .service(assets::disposal::list_asset_disposals)
        .service(assets::list_prepaid_expenses)
        .service(assets::create_prepaid_expense)
        .service(assets::amortize_period)
        .service(payroll::list_payroll_runs)
        .service(payroll::run_payroll)
        .service(payroll::adjustments::list_payroll_adjustments)
        .service(payroll::adjustments::post_payroll_adjustment)
        .service(industries::create_project)
        .service(industries::list_projects)
        .service(industries::record_project_cost)
        .service(industries::project_wip_summary)
        .service(industries::create_service_contract)
        .service(industries::list_service_contracts)
        .service(ops::register_document)
        .service(ops::upload_document)
        .service(ops::download_document)
        .service(ops::list_documents)
        .service(ops::list_audit_logs)
        .service(ops::backup::export_client_backup)
        .service(ops::backup::verify_client_backup)
        .service(ops::backup::restore_client_backup)
        .service(ops::db_health)
        .service(ops::readiness);
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, test};

    #[actix_web::test]
    async fn health_endpoint_returns_ok() {
        let app = test::init_service(App::new().service(health)).await;
        let req = test::TestRequest::get().uri("/health").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[actix_web::test]
    async fn root_landing_returns_ok_with_ui_link() {
        let app = test::init_service(App::new().service(root_landing)).await;
        let req = test::TestRequest::get().uri("/").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        let body = test::read_body(resp).await;
        let html = String::from_utf8_lossy(&body);
        assert!(html.contains("http://localhost:5173/"));
    }
}
