//! Maintenance CLI stubs (`migrate`, `backup`, `integrity-check`).

use std::env;

use tracing_subscriber::EnvFilter;

fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("migrate") => tracing::warn!("migrate: not implemented (P1)"),
        Some("backup") => tracing::warn!("backup: not implemented (P1)"),
        Some("integrity-check") => tracing::warn!("integrity-check: not implemented (P1)"),
        Some(other) => {
            tracing::warn!(command = %other, "unknown command; expected migrate | backup | integrity-check")
        }
        None => tracing::info!("usage: tools <migrate|backup|integrity-check>"),
    }
}
