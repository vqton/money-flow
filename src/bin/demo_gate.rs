//! Gate một lệnh cho demo data: reset -> seed -> kiểm bất biến -> seed lại.
//!
//! `cargo run --bin demo_gate` — exit 0 là PASS. Chỉ xoá/tạo 2 DB demo.
//! `DEMO_PG` = URL PostgreSQL local không kèm tên DB.

use std::{
    env,
    error::Error,
    io::{Read, Write},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Stdio},
    str::FromStr,
    thread::sleep,
    time::Duration,
};

use rust_decimal::Decimal;
use sqlx::{Connection, PgConnection, postgres::PgConnectOptions};

type Res<T> = Result<T, Box<dyn Error>>;

const CONTROL: &str = "accounting_demo_control";
const COMPANIES: &[(&str, &str, &str)] = &[
    ("0000000099", "TT99_2025", "accounting_client_0000000099"),
    ("0000000133", "TT133_2016", "accounting_client_0000000133"),
];
const ADDR: &str = "127.0.0.1:8099";

/// (tên, câu SQL phải trả về 0)
const CHECKS: &[(&str, &str)] = &[
    (
        "bút toán lệch",
        "select count(*) from (select voucher_id from voucher_lines group by 1 having sum(debit)<>sum(credit)) x",
    ),
    (
        "công nợ KH lệch 131",
        "select (select coalesce(sum(case when direction='INCREASE' then amount else -amount end),0) from ar_ap_ledger where partner_type='CUSTOMER')
              - (select coalesce(sum(debit-credit),0) from voucher_lines where account_code='131')",
    ),
    (
        "công nợ NCC lệch 331",
        "select (select coalesce(sum(case when direction='INCREASE' then amount else -amount end),0) from ar_ap_ledger where partner_type='SUPPLIER')
              - (select coalesce(sum(credit-debit),0) from voucher_lines where account_code='331')",
    ),
    (
        "kho lệch 156",
        "select round((select sum(total_value) from inventory_balances) - (select sum(debit-credit) from voucher_lines where account_code='156'),0)",
    ),
    (
        "tồn kho âm",
        "select count(*) from inventory_balances where qty_on_hand<0 or total_value<0",
    ),
    (
        "tồn kho âm theo thời điểm",
        "select count(*) from (select sum(case when movement_type in ('ISSUE','TRANSFER_OUT','RETURN_OUT') then -qty else qty end)
          over (partition by warehouse_id,item_id order by movement_date,id) b from inventory_movements) x where b<0",
    ),
    (
        "quỹ âm theo thời điểm",
        "select count(*) from (select sum(l.debit-l.credit) over (partition by l.account_code order by v.posting_date, v.id) b
          from voucher_lines l join vouchers v on v.id=l.voucher_id where l.account_code ~ '^11[12]') x where b<0",
    ),
    (
        "TK 5-9 còn số dư",
        "select count(*) from (select account_code from voucher_lines where account_code ~ '^[5-9]' group by 1 having sum(debit)<>sum(credit)) x",
    ),
    (
        "trùng số chứng từ",
        "select count(*)-count(distinct voucher_number) from vouchers",
    ),
    (
        "kỳ chưa đóng",
        "select count(*) from accounting_periods where not is_closed",
    ),
    (
        "có trả hàng mua RETURN_OUT",
        "select case when count(*) > 0 then 0 else 1 end from inventory_movements where movement_type='RETURN_OUT'",
    ),
    (
        "có chứng từ đảo FULL_REVERSAL",
        "select case when count(*) > 0 then 0 else 1 end from vouchers where correction_type='FULL_REVERSAL' and status='POSTED'",
    ),
    (
        "có chứng từ điều chỉnh ADJUSTMENT",
        "select case when count(*) > 0 then 0 else 1 end from vouchers where correction_type='ADJUSTMENT' and status='POSTED'",
    ),
    (
        "có chênh lệch tỷ giá FX",
        "select case when (select count(*) from exchange_rates) > 0 and (select count(*) from fx_revaluation_runs where voucher_id is not null) > 0 then 0 else 1 end",
    ),
    (
        "có thuế TNDN 8211/3334",
        "select case when (select count(*) from cit_provision_runs where voucher_id is not null) > 0 and (select count(*) from voucher_lines where account_code='8211') > 0 and (select count(*) from voucher_lines where account_code='3334') > 0 then 0 else 1 end",
    ),
    (
        "xây lắp & dịch vụ WIP khớp 154",
        "select case when (select count(*) from construction_projects) > 0 and (select count(*) from service_contracts) > 0 and (select count(*) from project_costs) > 0 then round((select sum(amount) from project_costs) - (select coalesce(sum(debit-credit),0) from voucher_lines where account_code='154'), 0) else 1 end",
    ),
    (
        "có chứng từ đính kèm XML DEMO",
        "select case when (select count(*) from documents where file_name='demo_hdon_0000999.xml' and linked_voucher_id is not null) > 0 then 0 else 1 end",
    ),
];

const SNAPSHOT: &str = "select concat_ws('|', (select count(*) from vouchers), (select count(*) from voucher_lines),
  (select sum(debit) from voucher_lines), (select count(*) from inventory_movements), (select count(*) from ar_ap_allocations))";

/// Tắt server kể cả khi gate thoát sớm vì lỗi.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn run(cmd: &mut Command) -> Res<()> {
    let status = cmd.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{cmd:?} -> {status}").into())
    }
}

fn healthy() -> bool {
    let Ok(mut stream) = TcpStream::connect(ADDR) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let request = format!("GET /health HTTP/1.1\r\nHost: {ADDR}\r\nConnection: close\r\n\r\n");
    let mut head = [0_u8; 12];
    stream.write_all(request.as_bytes()).is_ok()
        && stream.read_exact(&mut head).is_ok()
        && head.ends_with(b"200")
}

#[tokio::main]
async fn main() -> Res<()> {
    let pg = env::var("DEMO_PG").unwrap_or_else(|_| "postgres://dev:123456@127.0.0.1:5432".into());
    let pg = pg.trim_end_matches('/');
    let admin = PgConnectOptions::from_str(&format!("{pg}/postgres"))?;
    if !["127.0.0.1", "localhost", "::1"].contains(&admin.get_host()) {
        return Err("Từ chối: chỉ chạy với PostgreSQL local.".into());
    }
    if TcpStream::connect(ADDR).is_ok() {
        return Err(format!("{ADDR} đang bận, dừng server cũ trước.").into());
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let exe = env::current_exe()?;
    let bin_dir = exe.parent().ok_or("không tìm thấy thư mục bin")?;
    let bin = |name: &str| bin_dir.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    let child = |program: &Path| {
        let mut cmd = Command::new(program);
        cmd.current_dir(root)
            .env("CONTROL_DATABASE_URL", format!("{pg}/{CONTROL}"))
            .env("BIND_ADDR", ADDR)
            .env("BASE_URL", format!("http://{ADDR}"))
            .env("DEMO_MST", "0000000099")
            .env("SEED_USER", "admin_dev")
            .env("SEED_DEV_PASSWORD", "DevPass@2026")
            .env("COOKIE_SECURE", "false")
            .env("PYTHONIOENCODING", "utf-8");
        cmd
    };

    // Không dùng `--bins`: Windows không cho ghi đè demo_gate.exe đang chạy.
    let mut build = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    build
        .current_dir(root)
        .args(["build", "--bin", "accounting", "--bin", "seed_dev_users"]);
    run(&mut build)?;

    let mut conn = PgConnection::connect_with(&admin).await?;
    for (_, _, client_db) in COMPANIES {
        sqlx::query(&format!("drop database if exists {client_db} with (force)"))
            .execute(&mut conn)
            .await?;
    }
    for statement in [
        format!("drop database if exists {CONTROL} with (force)"),
        format!("create database {CONTROL}"),
    ] {
        sqlx::query(&statement).execute(&mut conn).await?;
    }
    conn.close().await?;
    run(&mut child(&bin("seed_dev_users")))?;

    let python = env::var("PYTHON")
        .unwrap_or_else(|_| if cfg!(windows) { "python" } else { "python3" }.into());
    let seed = |mst: &str, regime: &str| {
        let mut cmd = child(Path::new(&python));
        cmd.arg("scripts/seed_demo.py")
            .env("DEMO_MST", mst)
            .env("DEMO_REGIME", regime);
        run(&mut cmd)
    };

    let mut snapshots: Vec<(&str, &str, &str, String, String)> =
        Vec::with_capacity(COMPANIES.len());
    {
        let log = std::fs::File::create(bin_dir.join("demo_server.log"))?;
        let mut server = Server(
            child(&bin("accounting"))
                .stdout(Stdio::from(log.try_clone()?))
                .stderr(Stdio::from(log))
                .spawn()?,
        );
        let mut up = false;
        for _ in 0..60 {
            if server.0.try_wait()?.is_some() {
                break;
            }
            up = healthy();
            if up {
                break;
            }
            sleep(Duration::from_millis(500));
        }
        if !up {
            return Err(format!(
                "Server không lên, xem {}",
                bin_dir.join("demo_server.log").display()
            )
            .into());
        }
        for &(mst, regime, client_db) in COMPANIES {
            let client_url = format!("{pg}/{client_db}");
            seed(mst, regime)?;
            let mut db = PgConnection::connect(&client_url).await?;
            let first: String = sqlx::query_scalar(SNAPSHOT).fetch_one(&mut db).await?;
            seed(mst, regime)?;
            let second: String = sqlx::query_scalar(SNAPSHOT).fetch_one(&mut db).await?;
            db.close().await?;
            snapshots.push((mst, regime, client_db, first, second));
        }
    }

    let mut failed = false;
    for (mst, regime, client_db, first, second) in &snapshots {
        let client_url = format!("{pg}/{client_db}");
        let mut db = PgConnection::connect(&client_url).await?;
        for (name, query) in CHECKS {
            let value: Option<Decimal> = sqlx::query_scalar(&format!("select ({query})::numeric"))
                .fetch_one(&mut db)
                .await?;
            let ok = value.is_some_and(|v| v.is_zero());
            failed |= !ok;
            let shown = value.map_or_else(|| "NULL".into(), |v| v.to_string());
            println!(
                "{}  [{mst}/{regime}] {name}: {shown}",
                if ok { "PASS" } else { "FAIL" }
            );
        }
        db.close().await?;
        if first != second {
            failed = true;
            println!("FAIL  [{mst}/{regime}] idempotent: {first} != {second}");
        }
        println!("SNAPSHOT [{mst}/{regime}] {first}");
    }
    println!("GATE {}", if failed { "FAIL" } else { "PASS" });
    if failed {
        std::process::exit(1);
    }
    Ok(())
}
