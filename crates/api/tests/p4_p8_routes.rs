use std::sync::{Arc, Mutex};

use api::ApiError;
use api::ap::{ApApiState, ap_router};
use api::ar::{ArApiState, ar_router};
use api::auth::{AuthBackend, SessionContext};
use api::close_practice::{ClosePracticeState, close_practice_router};
use api::einv::{EInvState, einv_router};
use api::inv_fa_cost::{InvFaCostState, inv_fa_cost_router};
use api::tax_pay::{TaxPayState, tax_pay_router};
use app::AppError;
use app::ap::{ApRepo, VendorBill, VendorBillStatus};
use app::ar::{ArRepo, SalesInvoice, SalesInvoiceStatus};
use app::close_practice::{CloseRepo, CloseRun, PracticeRepo, PracticeTask, TaskStatus};
use app::einv::{EInvRepo, EInvoice};
use app::inv_fa_cost::{CostPool, CostRepo, FaAsset, FaRepo, InvItem, InvRepo};
use app::ports::AuditSink;
use app::tax_pay::{PayRepo, PayRun, TaxRepo, TaxReturn, TaxReturnStatus, TaxType};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::AccountingError;
use domain::ap::Supplier;
use domain::ar::{Customer, RevenueRecognitionMode};
use domain::auth::Role;
use domain::einv::EInvoiceStatus;
use domain::inv::CostingMethod;
use domain::{CompanyId, Money, UserId};
use tower::ServiceExt;
use uuid::Uuid;

struct StubAuth {
    company_id: CompanyId,
    user_id: UserId,
}

impl AuthBackend for StubAuth {
    fn login(&self, _: &str, _: &str) -> Result<(String, UserId, String), ApiError> {
        Err(ApiError::unauthorized("unused"))
    }
    fn revoke_session(&self, _: &str) -> Result<(), ApiError> {
        Ok(())
    }
    fn resolve_session(&self, token: &str) -> Result<SessionContext, ApiError> {
        if token == "valid-token" {
            Ok(SessionContext {
                session_id: "s1".into(),
                user_id: self.user_id,
                is_system_admin: false,
            })
        } else {
            Err(ApiError::unauthorized("invalid token"))
        }
    }
    fn user_company_role(
        &self,
        user_id: UserId,
        company_id: CompanyId,
    ) -> Result<Option<Role>, ApiError> {
        if user_id == self.user_id && company_id == self.company_id {
            Ok(Some(Role::ChiefAccountant))
        } else {
            Ok(None)
        }
    }
    fn create_user(&self, _: &str, _: &str, _: bool) -> Result<UserId, ApiError> {
        Err(ApiError::forbidden("unused"))
    }
    fn assign_company(&self, _: UserId, _: &str, _: &str) -> Result<(), ApiError> {
        Err(ApiError::forbidden("unused"))
    }
}

struct NoopAudit;
impl AuditSink for NoopAudit {
    fn record(
        &self,
        _: Option<CompanyId>,
        _: UserId,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), AccountingError> {
        Ok(())
    }
}

#[derive(Default)]
struct MemRepo {
    suppliers: Mutex<Vec<Supplier>>,
    customers: Mutex<Vec<Customer>>,
    items: Mutex<Vec<InvItem>>,
    tasks: Mutex<Vec<PracticeTask>>,
    einv: Mutex<Vec<EInvoice>>,
}

impl ApRepo for MemRepo {
    fn create_supplier(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        is_foreign: bool,
        is_related_party: bool,
    ) -> Result<Supplier, AppError> {
        let mut g = self.suppliers.lock().expect("lock");
        let s = Supplier {
            id: (g.len() + 1) as i64,
            company_id,
            tax_code: tax_code.into(),
            name: name.into(),
            is_foreign,
            is_related_party,
            active: true,
        };
        g.push(s.clone());
        Ok(s)
    }
    fn list_suppliers(&self, _: CompanyId) -> Result<Vec<Supplier>, AppError> {
        Ok(self.suppliers.lock().expect("lock").clone())
    }
    fn create_bill_draft(
        &self,
        _: CompanyId,
        _: i64,
        _: &str,
        _: Money,
        _: &str,
    ) -> Result<VendorBill, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn get_bill(&self, _: CompanyId, _: i64) -> Result<VendorBill, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn update_bill_status(
        &self,
        _: CompanyId,
        _: i64,
        _: VendorBillStatus,
    ) -> Result<VendorBill, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn list_open_bills(&self, _: CompanyId) -> Result<Vec<VendorBill>, AppError> {
        Ok(vec![])
    }
}

impl ArRepo for MemRepo {
    fn create_customer(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        credit_limit: Money,
        payment_terms_days: i64,
    ) -> Result<Customer, AppError> {
        let mut g = self.customers.lock().expect("lock");
        let c = Customer {
            id: (g.len() + 1) as i64,
            company_id,
            tax_code: tax_code.into(),
            name: name.into(),
            credit_limit,
            payment_terms_days,
            active: true,
        };
        g.push(c.clone());
        Ok(c)
    }
    fn list_customers(&self, _: CompanyId) -> Result<Vec<Customer>, AppError> {
        Ok(self.customers.lock().expect("lock").clone())
    }
    fn get_customer(&self, _: CompanyId, _: i64) -> Result<Customer, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn customer_outstanding(&self, _: CompanyId, _: i64) -> Result<Money, AppError> {
        Ok(Money::parse_exact("0")?)
    }
    fn create_invoice_draft(
        &self,
        _: CompanyId,
        _: i64,
        _: &str,
        _: Money,
        _: &str,
        _: RevenueRecognitionMode,
    ) -> Result<SalesInvoice, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn get_invoice(&self, _: CompanyId, _: i64) -> Result<SalesInvoice, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn update_invoice_status(
        &self,
        _: CompanyId,
        _: i64,
        _: SalesInvoiceStatus,
    ) -> Result<SalesInvoice, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn list_open_invoices(&self, _: CompanyId) -> Result<Vec<SalesInvoice>, AppError> {
        Ok(vec![])
    }
}

impl InvRepo for MemRepo {
    fn create_item(
        &self,
        company_id: CompanyId,
        sku: &str,
        name: &str,
        costing_method: CostingMethod,
    ) -> Result<InvItem, AppError> {
        let mut g = self.items.lock().expect("lock");
        let i = InvItem {
            id: (g.len() + 1) as i64,
            company_id,
            sku: sku.into(),
            name: name.into(),
            costing_method,
            active: true,
        };
        g.push(i.clone());
        Ok(i)
    }
    fn list_items(&self, _: CompanyId) -> Result<Vec<InvItem>, AppError> {
        Ok(self.items.lock().expect("lock").clone())
    }
}

impl FaRepo for MemRepo {
    fn create_asset(
        &self,
        _: CompanyId,
        _: &str,
        _: &str,
        _: Money,
        _: i64,
        _: bool,
    ) -> Result<FaAsset, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn get_asset(&self, _: CompanyId, _: i64) -> Result<FaAsset, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
}

impl CostRepo for MemRepo {
    fn upsert_pool(
        &self,
        _: CompanyId,
        _: &str,
        _: Money,
        _: Money,
        _: Money,
        _: Money,
        _: Money,
    ) -> Result<CostPool, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
    fn get_pool(&self, _: CompanyId, _: &str) -> Result<CostPool, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
}

impl TaxRepo for MemRepo {
    fn upsert_return(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        tax_type: TaxType,
        taxable_amount: Money,
        tax_payable: Money,
    ) -> Result<TaxReturn, AppError> {
        Ok(TaxReturn {
            id: 1,
            company_id,
            period_ym: period_ym.into(),
            tax_type,
            taxable_amount,
            tax_payable,
            status: TaxReturnStatus::Draft,
        })
    }
    fn mark_ready_to_sign(&self, _: CompanyId, _: i64) -> Result<TaxReturn, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
}

impl PayRepo for MemRepo {
    fn upsert_pay_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        gross_total: Money,
        employee_ins_total: Money,
        employer_ins_total: Money,
        pit_total: Money,
    ) -> Result<PayRun, AppError> {
        Ok(PayRun {
            id: 1,
            company_id,
            period_ym: period_ym.into(),
            gross_total,
            employee_ins_total,
            employer_ins_total,
            pit_total,
        })
    }
    fn get_pay_run(&self, _: CompanyId, _: &str) -> Result<PayRun, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
}

impl CloseRepo for MemRepo {
    fn record_close_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        total_revenue: Money,
        total_expense: Money,
        net_profit_421: Money,
    ) -> Result<CloseRun, AppError> {
        Ok(CloseRun {
            id: 1,
            company_id,
            period_ym: period_ym.into(),
            total_revenue,
            total_expense,
            net_profit_421,
        })
    }
    fn get_close_run(&self, _: CompanyId, _: &str) -> Result<CloseRun, AppError> {
        Err(AppError::NotFound("unused".into()))
    }
}

impl PracticeRepo for MemRepo {
    fn create_task(
        &self,
        company_id: CompanyId,
        title: &str,
        aml_flagged: bool,
    ) -> Result<PracticeTask, AppError> {
        let mut g = self.tasks.lock().expect("lock");
        let t = PracticeTask {
            id: (g.len() + 1) as i64,
            company_id,
            title: title.into(),
            aml_flagged,
            status: TaskStatus::Open,
        };
        g.push(t.clone());
        Ok(t)
    }
    fn list_tasks(&self, _: CompanyId) -> Result<Vec<PracticeTask>, AppError> {
        Ok(self.tasks.lock().expect("lock").clone())
    }
}

impl EInvRepo for MemRepo {
    fn issue_invoice(
        &self,
        company_id: CompanyId,
        symbol: &str,
        invoice_no: &str,
        total_amount: Money,
        idempotency_key: &str,
    ) -> Result<EInvoice, AppError> {
        let mut g = self.einv.lock().expect("lock");
        let i = EInvoice {
            id: (g.len() + 1) as i64,
            company_id,
            symbol: symbol.into(),
            invoice_no: invoice_no.into(),
            total_amount,
            idempotency_key: idempotency_key.into(),
            status: EInvoiceStatus::Issued,
        };
        g.push(i.clone());
        Ok(i)
    }
    fn list_invoices(&self, _: CompanyId) -> Result<Vec<EInvoice>, AppError> {
        Ok(self.einv.lock().expect("lock").clone())
    }
}

#[tokio::test]
async fn p4_to_p8_routers_require_auth_and_handle_nominal_requests() {
    let cid = CompanyId(Uuid::new_v4());
    let uid = UserId(Uuid::new_v4());
    let auth: Arc<dyn AuthBackend> = Arc::new(StubAuth {
        company_id: cid,
        user_id: uid,
    });
    let repo = Arc::new(MemRepo::default());
    let audit = Arc::new(NoopAudit);

    let app = ap_router(ApApiState {
        auth: Arc::clone(&auth),
        repo: Arc::clone(&repo),
        audit: Arc::clone(&audit),
    })
    .merge(ar_router(ArApiState {
        auth: Arc::clone(&auth),
        repo: Arc::clone(&repo),
        audit: Arc::clone(&audit),
    }))
    .merge(inv_fa_cost_router(InvFaCostState {
        auth: Arc::clone(&auth),
        repo: Arc::clone(&repo),
        audit: Arc::clone(&audit),
    }))
    .merge(tax_pay_router(TaxPayState {
        auth: Arc::clone(&auth),
        repo: Arc::clone(&repo),
        audit: Arc::clone(&audit),
    }))
    .merge(close_practice_router(ClosePracticeState {
        auth: Arc::clone(&auth),
        repo: Arc::clone(&repo),
        audit: Arc::clone(&audit),
    }))
    .merge(einv_router(EInvState { auth, repo, audit }));

    // 401 without bearer token
    let unauth = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/v1/companies/{}/ap/suppliers", cid.0))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // 201 on AP supplier
    let ap_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{}/ap/suppliers", cid.0))
                .header("authorization", "Bearer valid-token")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"tax_code":"0101","name":"NCC"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(ap_res.status(), StatusCode::CREATED);

    // 201 on EINV online issuance
    let einv_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{}/einv/invoices", cid.0))
                .header("authorization", "Bearer valid-token")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"symbol":"1C26TAA","invoice_no":"001","total_amount":"1000000","idempotency_key":"k1","is_online":true}"#,
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(einv_res.status(), StatusCode::CREATED);
}
