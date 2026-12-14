//! SQLite repositories for `CLOSE` & `PRACTICE` (`SPEC-CLOSE-001`, `SPEC-PRAC-001`).

use app::AppError;
use app::close_practice::{CloseRepo, CloseRun, PracticeRepo, PracticeTask, TaskStatus};
use domain::ids::CompanyId;
use domain::money::Money;
use rusqlite::{Connection, OptionalExtension, params};

pub struct SqliteClosePracticeRepo<'a> {
    pub conn: &'a Connection,
}

fn parse_task_status(raw: &str) -> Result<TaskStatus, AppError> {
    match raw {
        "OPEN" => Ok(TaskStatus::Open),
        "IN_PROGRESS" => Ok(TaskStatus::InProgress),
        "DONE" => Ok(TaskStatus::Done),
        other => Err(AppError::Storage(format!("unknown task status: {other}"))),
    }
}

impl CloseRepo for SqliteClosePracticeRepo<'_> {
    fn record_close_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        total_revenue: Money,
        total_expense: Money,
        net_profit_421: Money,
    ) -> Result<CloseRun, AppError> {
        self.conn
            .execute(
                "INSERT INTO close_runs
                 (company_id, period_ym, total_revenue, total_expense, net_profit_421, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'CLOSED')",
                params![
                    company_id.0.to_string(),
                    period_ym,
                    total_revenue.as_decimal().to_string(),
                    total_expense.as_decimal().to_string(),
                    net_profit_421.as_decimal().to_string(),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        self.get_close_run(company_id, period_ym)
    }

    fn get_close_run(&self, company_id: CompanyId, period_ym: &str) -> Result<CloseRun, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, period_ym, total_revenue, total_expense, net_profit_421
                 FROM close_runs
                 WHERE company_id = ?1 AND period_ym = ?2",
                params![company_id.0.to_string(), period_ym],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| AppError::Storage(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("close run {period_ym} not found")))?;

        Ok(CloseRun {
            id: row.0,
            company_id,
            period_ym: row.1,
            total_revenue: Money::parse_exact(&row.2)?,
            total_expense: Money::parse_exact(&row.3)?,
            net_profit_421: Money::parse_exact(&row.4)?,
        })
    }
}

impl PracticeRepo for SqliteClosePracticeRepo<'_> {
    fn create_task(
        &self,
        company_id: CompanyId,
        title: &str,
        aml_flagged: bool,
    ) -> Result<PracticeTask, AppError> {
        self.conn
            .execute(
                "INSERT INTO practice_tasks (company_id, title, aml_flagged, status)
                 VALUES (?1, ?2, ?3, 'OPEN')",
                params![company_id.0.to_string(), title, i64::from(aml_flagged)],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(PracticeTask {
            id,
            company_id,
            title: title.to_string(),
            aml_flagged,
            status: TaskStatus::Open,
        })
    }

    fn list_tasks(&self, company_id: CompanyId) -> Result<Vec<PracticeTask>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, title, aml_flagged, status
                 FROM practice_tasks
                 WHERE company_id = ?1
                 ORDER BY id ASC",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![company_id.0.to_string()], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            let row = r.map_err(|e| AppError::Storage(e.to_string()))?;
            out.push(PracticeTask {
                id: row.0,
                company_id,
                title: row.1,
                aml_flagged: row.2 != 0,
                status: parse_task_status(&row.3)?,
            });
        }
        Ok(out)
    }
}
