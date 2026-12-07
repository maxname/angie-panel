use std::path::Path;
use std::str::FromStr;

use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;

pub async fn connect(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    let db_path = data_dir.join("panel.db");
    let opts = SqliteConnectOptions::from_str(&format!("sqlite://{}", db_path.display()))
        .context("db url")?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(std::time::Duration::from_secs(5))
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(opts)
        .await
        .with_context(|| format!("opening {}", db_path.display()))?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("running migrations")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&db_path) {
            let mut perms = meta.permissions();
            perms.set_mode(0o600);
            let _ = std::fs::set_permissions(&db_path, perms);
        }
    }

    Ok(pool)
}

pub fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock before unix epoch")
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo;

    /// A database dumped from a panel.db that sqlx 0.8.6 created and migrated
    /// (all of 0001..=0029, plus a few rows). Upgrading sqlx must not strand an
    /// installed panel: the migrator has to accept the `_sqlx_migrations`
    /// bookkeeping and checksums the old version wrote, and the data has to
    /// read back through the current row mappings.
    const LEGACY_DUMP: &str = include_str!("../tests/fixtures/panel-sqlx-0.8.6.sql");

    #[tokio::test]
    async fn opens_database_created_by_sqlx_0_8() {
        let dir = tempfile::tempdir().unwrap();
        let opts = SqliteConnectOptions::new()
            .filename(dir.path().join("panel.db"))
            .create_if_missing(true)
            // As `sqlite3 .dump` itself does: the dump creates tables in an
            // order that does not respect their foreign keys.
            .foreign_keys(false);
        let seed = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opts)
            .await
            .unwrap();
        sqlx::raw_sql(LEGACY_DUMP).execute(&seed).await.unwrap();
        seed.close().await;

        let db = connect(dir.path()).await.expect("legacy database opens");

        // Nothing was re-applied: the fixture's own bookkeeping rows survive.
        let legacy_rows: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM _sqlx_migrations \
             WHERE version <= 29 AND success = 1 AND installed_on = '2026-12-07 20:47:40'",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(legacy_rows, 29);

        let hosts = repo::list_hosts(&db).await.unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].domains, vec!["example.com".to_string()]);
        assert_eq!(hosts[0].forward_port, 8080);
        assert_eq!(hosts[0].certificate_id, Some(1));
        assert_eq!(repo::list_certs(&db).await.unwrap().len(), 1);
        assert_eq!(repo::list_streams(&db).await.unwrap().len(), 1);
        assert_eq!(
            repo::get_setting(&db, "fixture").await.unwrap().as_deref(),
            Some("sqlx-0.8.6")
        );

        // And it is still writable.
        repo::set_setting(&db, "fixture", "sqlx-0.9").await.unwrap();
    }
}
