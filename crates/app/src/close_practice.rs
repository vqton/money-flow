//! Application services and ports for `CLOSE` & `PRACTICE` (`SPEC-CLOSE-001`, `SPEC-PRAC-001`).

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::auth::Role;
use domain::close::compute_net_profit_421;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseRun {
    pub id: i64,
    pub company_id: CompanyId,
    pub period_ym: String,
    pub total_revenue: Money,
    pub total_expense: Money,
    pub net_profit_421: Money,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Open,
    InProgress,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeTask {
    pub id: i64,
    pub company_id: CompanyId,
    pub title: String,
    pub aml_flagged: bool,
    pub status: TaskStatus,
}

pub trait CloseRepo {
    fn record_close_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        total_revenue: Money,
        total_expense: Money,
        net_profit_421: Money,
    ) -> Result<CloseRun, AppError>;

    fn get_close_run(&self, company_id: CompanyId, period_ym: &str) -> Result<CloseRun, AppError>;
}

pub trait PracticeRepo {
    fn create_task(
        &self,
        company_id: CompanyId,
        title: &str,
        aml_flagged: bool,
    ) -> Result<PracticeTask, AppError>;

    fn list_tasks(&self, company_id: CompanyId) -> Result<Vec<PracticeTask>, AppError>;
}

pub struct CloseService<'a, R: CloseRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: CloseRepo, A: AuditSink> CloseService<'a, R, A> {
    pub fn execute_close(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        period_ym: &str,
        total_revenue: Money,
        total_expense: Money,
    ) -> Result<CloseRun, AppError> {
        if role != Role::ChiefAccountant {
            return Err(AppError::Forbidden(
                "only ChiefAccountant can execute period close".into(),
            ));
        }
        let net = compute_net_profit_421(total_revenue, total_expense)?;
        let run =
            self.repo
                .record_close_run(company_id, period_ym, total_revenue, total_expense, net)?;
        self.audit.record(
            Some(company_id),
            actor,
            "PERIOD_CLOSE_911",
            "close_run",
            &run.id.to_string(),
            &format!("{{\"period_ym\":\"{}\"}}", run.period_ym),
        )?;
        Ok(run)
    }
}

pub struct PracticeService<'a, R: PracticeRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: PracticeRepo, A: AuditSink> PracticeService<'a, R, A> {
    pub fn create_task(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        title: &str,
        aml_flagged: bool,
    ) -> Result<PracticeTask, AppError> {
        if matches!(role, Role::SystemAdmin | Role::Auditor) {
            return Err(AppError::Forbidden(
                "role cannot create practice tasks".into(),
            ));
        }
        if title.trim().is_empty() {
            return Err(AppError::Validation("task title is required".into()));
        }
        let task = self
            .repo
            .create_task(company_id, title.trim(), aml_flagged)?;
        self.audit.record(
            Some(company_id),
            actor,
            "CREATE_PRACTICE_TASK",
            "practice_task",
            &task.id.to_string(),
            &format!("{{\"aml_flagged\":{}}}", task.aml_flagged),
        )?;
        Ok(task)
    }
}
