//! `ClientPool`-backed repository adapters for AP, AR, INV/FA/COST, TAX/PAY, CLOSE/PRACTICE, and EINV.

use std::sync::Arc;

use crate::ap_repo::SqliteApRepo;
use crate::ar_repo::SqliteArRepo;
use crate::close_practice_repo::SqliteClosePracticeRepo;
use crate::einv_repo::SqliteEInvRepo;
use crate::inv_fa_cost_repo::SqliteInvFaCostRepo;
use crate::pool::ClientPool;
use crate::tax_pay_repo::SqliteTaxPayRepo;
use app::AppError;
use app::ap::{ApRepo, VendorBill, VendorBillStatus};
use app::ar::{ArRepo, SalesInvoice, SalesInvoiceStatus};
use app::close_practice::{CloseRepo, CloseRun, PracticeRepo, PracticeTask};
use app::einv::{EInvRepo, EInvoice};
use app::inv_fa_cost::{CostPool, CostRepo, FaAsset, FaRepo, InvItem, InvRepo};
use app::ports::AuditSink;
use app::tax_pay::{PayRepo, PayRun, TaxRepo, TaxReturn, TaxType};
use domain::AccountingError;
use domain::ap::Supplier;
use domain::ar::{Customer, RevenueRecognitionMode};
use domain::inv::CostingMethod;
use domain::{CompanyId, Money, UserId};

/// `ClientPool`-backed [`AuditSink`] for module services.
#[derive(Clone)]
pub struct PoolAuditSink {
    pub pool: Arc<ClientPool>,
}

impl AuditSink for PoolAuditSink {
    fn record(
        &self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
    ) -> Result<(), AccountingError> {
        let Some(cid) = company_id else {
            return Ok(());
        };
        let writer = self
            .pool
            .writer(cid.as_str())
            .map_err(|_| AccountingError::EmptyAccount)?;
        let actor_s = actor.0.to_string();
        let action_s = action.to_string();
        let et_s = entity_type.to_string();
        let eid_s = entity_id.to_string();
        let det_s = details.to_string();
        writer
            .write_immediate(move |conn| {
                conn.execute(
                    "INSERT INTO audit_logs (company_id, actor, action, entity_type, entity_id, details)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    rusqlite::params![cid.as_str(), actor_s, action_s, et_s, eid_s, det_s],
                )?;
                Ok(())
            })
            .map_err(|_| AccountingError::EmptyAccount)
    }
}

/// `ClientPool`-backed adapter implementing all module repository traits.
#[derive(Clone)]
pub struct PoolModuleRepo {
    pub pool: Arc<ClientPool>,
}

impl PoolModuleRepo {
    fn write<T>(
        &self,
        company_id: CompanyId,
        f: impl FnOnce(&rusqlite::Connection) -> Result<T, AppError> + Send + 'static,
    ) -> Result<T, AppError>
    where
        T: Send + 'static,
    {
        let writer = self
            .pool
            .writer(&company_id.to_string())
            .map_err(|e| AppError::Storage(e.to_string()))?;
        writer
            .write_immediate(move |conn| {
                Ok(f(conn).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?)
            })
            .map_err(|e| AppError::Storage(e.to_string()))
    }

    fn read<T>(
        &self,
        company_id: CompanyId,
        f: impl FnOnce(&rusqlite::Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let conn = self
            .pool
            .reader(&company_id.to_string())
            .map_err(|e| AppError::Storage(e.to_string()))?;
        {
            let g = conn
                .lock()
                .map_err(|_| AppError::Storage("reader lock".into()))?;
            f(&g)
        }
    }
}

impl ApRepo for PoolModuleRepo {
    fn create_supplier(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        is_foreign: bool,
        is_related_party: bool,
    ) -> Result<Supplier, AppError> {
        let tc = tax_code.to_string();
        let nm = name.to_string();
        self.write(company_id, move |c| {
            SqliteApRepo { conn: c }.create_supplier(
                company_id,
                &tc,
                &nm,
                is_foreign,
                is_related_party,
            )
        })
    }
    fn list_suppliers(&self, company_id: CompanyId) -> Result<Vec<Supplier>, AppError> {
        self.read(company_id, |c| {
            SqliteApRepo { conn: c }.list_suppliers(company_id)
        })
    }
    fn create_bill_draft(
        &self,
        company_id: CompanyId,
        supplier_id: i64,
        bill_no: &str,
        total_amount: Money,
        due_date: &str,
    ) -> Result<VendorBill, AppError> {
        let bn = bill_no.to_string();
        let dd = due_date.to_string();
        self.write(company_id, move |c| {
            SqliteApRepo { conn: c }.create_bill_draft(
                company_id,
                supplier_id,
                &bn,
                total_amount,
                &dd,
            )
        })
    }
    fn get_bill(&self, company_id: CompanyId, bill_id: i64) -> Result<VendorBill, AppError> {
        self.read(company_id, |c| {
            SqliteApRepo { conn: c }.get_bill(company_id, bill_id)
        })
    }
    fn update_bill_status(
        &self,
        company_id: CompanyId,
        bill_id: i64,
        status: VendorBillStatus,
    ) -> Result<VendorBill, AppError> {
        self.write(company_id, move |c| {
            SqliteApRepo { conn: c }.update_bill_status(company_id, bill_id, status)
        })
    }
    fn list_open_bills(&self, company_id: CompanyId) -> Result<Vec<VendorBill>, AppError> {
        self.read(company_id, |c| {
            SqliteApRepo { conn: c }.list_open_bills(company_id)
        })
    }
}

impl ArRepo for PoolModuleRepo {
    fn create_customer(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        credit_limit: Money,
        payment_terms_days: i64,
    ) -> Result<Customer, AppError> {
        let tc = tax_code.to_string();
        let nm = name.to_string();
        self.write(company_id, move |c| {
            SqliteArRepo { conn: c }.create_customer(
                company_id,
                &tc,
                &nm,
                credit_limit,
                payment_terms_days,
            )
        })
    }
    fn list_customers(&self, company_id: CompanyId) -> Result<Vec<Customer>, AppError> {
        self.read(company_id, |c| {
            SqliteArRepo { conn: c }.list_customers(company_id)
        })
    }
    fn get_customer(&self, company_id: CompanyId, customer_id: i64) -> Result<Customer, AppError> {
        self.read(company_id, |c| {
            SqliteArRepo { conn: c }.get_customer(company_id, customer_id)
        })
    }
    fn customer_outstanding(
        &self,
        company_id: CompanyId,
        customer_id: i64,
    ) -> Result<Money, AppError> {
        self.read(company_id, |c| {
            SqliteArRepo { conn: c }.customer_outstanding(company_id, customer_id)
        })
    }
    fn create_invoice_draft(
        &self,
        company_id: CompanyId,
        customer_id: i64,
        invoice_no: &str,
        total_amount: Money,
        due_date: &str,
        recognition_mode: RevenueRecognitionMode,
    ) -> Result<SalesInvoice, AppError> {
        let ino = invoice_no.to_string();
        let dd = due_date.to_string();
        self.write(company_id, move |c| {
            SqliteArRepo { conn: c }.create_invoice_draft(
                company_id,
                customer_id,
                &ino,
                total_amount,
                &dd,
                recognition_mode,
            )
        })
    }
    fn get_invoice(
        &self,
        company_id: CompanyId,
        invoice_id: i64,
    ) -> Result<SalesInvoice, AppError> {
        self.read(company_id, |c| {
            SqliteArRepo { conn: c }.get_invoice(company_id, invoice_id)
        })
    }
    fn update_invoice_status(
        &self,
        company_id: CompanyId,
        invoice_id: i64,
        status: SalesInvoiceStatus,
    ) -> Result<SalesInvoice, AppError> {
        self.write(company_id, move |c| {
            SqliteArRepo { conn: c }.update_invoice_status(company_id, invoice_id, status)
        })
    }
    fn list_open_invoices(&self, company_id: CompanyId) -> Result<Vec<SalesInvoice>, AppError> {
        self.read(company_id, |c| {
            SqliteArRepo { conn: c }.list_open_invoices(company_id)
        })
    }
}

impl InvRepo for PoolModuleRepo {
    fn create_item(
        &self,
        company_id: CompanyId,
        sku: &str,
        name: &str,
        costing_method: CostingMethod,
    ) -> Result<InvItem, AppError> {
        let s = sku.to_string();
        let n = name.to_string();
        self.write(company_id, move |c| {
            SqliteInvFaCostRepo { conn: c }.create_item(company_id, &s, &n, costing_method)
        })
    }
    fn list_items(&self, company_id: CompanyId) -> Result<Vec<InvItem>, AppError> {
        self.read(company_id, |c| {
            SqliteInvFaCostRepo { conn: c }.list_items(company_id)
        })
    }
}

impl FaRepo for PoolModuleRepo {
    fn create_asset(
        &self,
        company_id: CompanyId,
        asset_code: &str,
        name: &str,
        cost: Money,
        useful_life_months: i64,
        is_passenger_car_under_9_seats: bool,
    ) -> Result<FaAsset, AppError> {
        let ac = asset_code.to_string();
        let n = name.to_string();
        self.write(company_id, move |c| {
            SqliteInvFaCostRepo { conn: c }.create_asset(
                company_id,
                &ac,
                &n,
                cost,
                useful_life_months,
                is_passenger_car_under_9_seats,
            )
        })
    }
    fn get_asset(&self, company_id: CompanyId, asset_id: i64) -> Result<FaAsset, AppError> {
        self.read(company_id, |c| {
            SqliteInvFaCostRepo { conn: c }.get_asset(company_id, asset_id)
        })
    }
}

impl CostRepo for PoolModuleRepo {
    fn upsert_pool(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        opening_wip_154: Money,
        direct_material_621: Money,
        direct_labor_622: Money,
        overhead_627: Money,
        closing_wip_154: Money,
    ) -> Result<CostPool, AppError> {
        let p = period_ym.to_string();
        self.write(company_id, move |c| {
            SqliteInvFaCostRepo { conn: c }.upsert_pool(
                company_id,
                &p,
                opening_wip_154,
                direct_material_621,
                direct_labor_622,
                overhead_627,
                closing_wip_154,
            )
        })
    }
    fn get_pool(&self, company_id: CompanyId, period_ym: &str) -> Result<CostPool, AppError> {
        self.read(company_id, |c| {
            SqliteInvFaCostRepo { conn: c }.get_pool(company_id, period_ym)
        })
    }
}

impl TaxRepo for PoolModuleRepo {
    fn upsert_return(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        tax_type: TaxType,
        taxable_amount: Money,
        tax_payable: Money,
    ) -> Result<TaxReturn, AppError> {
        let p = period_ym.to_string();
        self.write(company_id, move |c| {
            SqliteTaxPayRepo { conn: c }.upsert_return(
                company_id,
                &p,
                tax_type,
                taxable_amount,
                tax_payable,
            )
        })
    }
    fn mark_ready_to_sign(
        &self,
        company_id: CompanyId,
        return_id: i64,
    ) -> Result<TaxReturn, AppError> {
        self.write(company_id, move |c| {
            SqliteTaxPayRepo { conn: c }.mark_ready_to_sign(company_id, return_id)
        })
    }
}

impl PayRepo for PoolModuleRepo {
    fn upsert_pay_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        gross_total: Money,
        employee_ins_total: Money,
        employer_ins_total: Money,
        pit_total: Money,
    ) -> Result<PayRun, AppError> {
        let p = period_ym.to_string();
        self.write(company_id, move |c| {
            SqliteTaxPayRepo { conn: c }.upsert_pay_run(
                company_id,
                &p,
                gross_total,
                employee_ins_total,
                employer_ins_total,
                pit_total,
            )
        })
    }
    fn get_pay_run(&self, company_id: CompanyId, period_ym: &str) -> Result<PayRun, AppError> {
        self.read(company_id, |c| {
            SqliteTaxPayRepo { conn: c }.get_pay_run(company_id, period_ym)
        })
    }
}

impl CloseRepo for PoolModuleRepo {
    fn record_close_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        total_revenue: Money,
        total_expense: Money,
        net_profit_421: Money,
    ) -> Result<CloseRun, AppError> {
        let p = period_ym.to_string();
        self.write(company_id, move |c| {
            SqliteClosePracticeRepo { conn: c }.record_close_run(
                company_id,
                &p,
                total_revenue,
                total_expense,
                net_profit_421,
            )
        })
    }
    fn get_close_run(&self, company_id: CompanyId, period_ym: &str) -> Result<CloseRun, AppError> {
        self.read(company_id, |c| {
            SqliteClosePracticeRepo { conn: c }.get_close_run(company_id, period_ym)
        })
    }
}

impl PracticeRepo for PoolModuleRepo {
    fn create_task(
        &self,
        company_id: CompanyId,
        title: &str,
        aml_flagged: bool,
    ) -> Result<PracticeTask, AppError> {
        let t = title.to_string();
        self.write(company_id, move |c| {
            SqliteClosePracticeRepo { conn: c }.create_task(company_id, &t, aml_flagged)
        })
    }
    fn list_tasks(&self, company_id: CompanyId) -> Result<Vec<PracticeTask>, AppError> {
        self.read(company_id, |c| {
            SqliteClosePracticeRepo { conn: c }.list_tasks(company_id)
        })
    }
}

impl EInvRepo for PoolModuleRepo {
    fn issue_invoice(
        &self,
        company_id: CompanyId,
        symbol: &str,
        invoice_no: &str,
        total_amount: Money,
        idempotency_key: &str,
    ) -> Result<EInvoice, AppError> {
        let s = symbol.to_string();
        let n = invoice_no.to_string();
        let k = idempotency_key.to_string();
        self.write(company_id, move |c| {
            SqliteEInvRepo { conn: c }.issue_invoice(company_id, &s, &n, total_amount, &k)
        })
    }
    fn list_invoices(&self, company_id: CompanyId) -> Result<Vec<EInvoice>, AppError> {
        self.read(company_id, |c| {
            SqliteEInvRepo { conn: c }.list_invoices(company_id)
        })
    }
}

impl app::setup_reports::SetupReportsRepo for PoolModuleRepo {
    fn upsert_settings(
        &self,
        s: &app::setup_reports::CompanySettings,
    ) -> Result<app::setup_reports::CompanySettings, AppError> {
        let cloned = s.clone();
        self.write(s.company_id, move |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }.upsert_settings(&cloned)
        })
    }

    fn get_settings(
        &self,
        company_id: CompanyId,
    ) -> Result<app::setup_reports::CompanySettings, AppError> {
        self.read(company_id, |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }.get_settings(company_id)
        })
    }

    fn get_opening_balances(
        &self,
        company_id: CompanyId,
    ) -> Result<app::setup_reports::OpeningBalancesState, AppError> {
        self.read(company_id, |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }
                .get_opening_balances(company_id)
        })
    }

    fn save_opening_balances(
        &self,
        company_id: CompanyId,
        as_of_date: &str,
        lines: &[domain::mig::OpeningBalanceLine],
    ) -> Result<(), AppError> {
        let date = as_of_date.to_string();
        let owned = lines.to_vec();
        self.write(company_id, move |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }
                .save_opening_balances(company_id, &date, &owned)
        })
    }

    fn read_b01_dn(
        &self,
        company_id: CompanyId,
    ) -> Result<app::setup_reports::B01DnSummary, AppError> {
        self.read(company_id, |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }.read_b01_dn(company_id)
        })
    }

    fn read_b02_dn(
        &self,
        company_id: CompanyId,
    ) -> Result<app::setup_reports::B02DnSummary, AppError> {
        self.read(company_id, |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }.read_b02_dn(company_id)
        })
    }

    fn read_b03_dn(
        &self,
        company_id: CompanyId,
    ) -> Result<app::setup_reports::B03DnSummary, AppError> {
        self.read(company_id, |c| {
            crate::setup_reports_repo::SqliteSetupReportsRepo { conn: c }.read_b03_dn(company_id)
        })
    }
}
