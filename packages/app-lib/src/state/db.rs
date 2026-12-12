use crate::state::DirectoryInfo;
use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions,
};
use sqlx::{Pool, Sqlite};
use std::path::Path;
use std::time::Duration;

pub(crate) async fn connect(
    app_identifier: &str,
) -> crate::Result<Pool<Sqlite>> {
    let settings_dir = DirectoryInfo::initial_settings_dir_path(app_identifier)
        .ok_or(crate::ErrorKind::FSError(
            "Could not find valid config dir".to_string(),
        ))?;

    crate::util::io::create_dir_all(&settings_dir).await?;

    let db_path = settings_dir.join("app.db");

    connect_app_db(&db_path).await
}

async fn connect_app_db(db_path: &Path) -> crate::Result<Pool<Sqlite>> {
    super::db_backup::maybe_backup_existing_app_db(db_path).await?;
    open_migrated_app_db(db_path).await
}

async fn open_migrated_app_db(db_path: &Path) -> crate::Result<Pool<Sqlite>> {
    let pool = open_app_db_pool(db_path).await?;

    if let Err(err) = stale_data_cleanup(&pool).await {
        tracing::warn!(
            "Failed to clean up stale data from state database before migrations: {err}"
        );
    }

    let mut migrator = sqlx::migrate!();
    migrator.set_ignore_missing(true);
    if let Err(e) = migrator.run(&pool).await {
        let err_str = e.to_string();
        if err_str.contains("was previously applied but has been modified") {
            tracing::warn!("Migration checksum mismatch detected, updating _sqlx_migrations table: {}", err_str);
            for migration in migrator.iter() {
                let checksum_bytes: &[u8] = migration.checksum.as_ref();
                let _ = sqlx::query("UPDATE _sqlx_migrations SET checksum = ? WHERE version = ?")
                    .bind(checksum_bytes)
                    .bind(migration.version)
                    .execute(&pool)
                    .await;
            }
            migrator.run(&pool).await?;
        } else if err_str.contains("duplicate column name") {
            tracing::warn!(
                "Migration hit duplicate column (manual workaround already applied?), ensuring settings columns idempotently: {}",
                err_str
            );
            ensure_settings_legacy_columns(&pool).await;
            for migration in migrator.iter() {
                if migration.version == 20261212120000 {
                    let checksum_bytes: &[u8] = migration.checksum.as_ref();
                    let _ = sqlx::query(
                        "INSERT OR IGNORE INTO _sqlx_migrations (version, description, installed_on, success, checksum, execution_time) VALUES (?, ?, CURRENT_TIMESTAMP, 1, ?, 0)",
                    )
                    .bind(migration.version)
                    .bind(migration.description.as_ref())
                    .bind(checksum_bytes)
                    .execute(&pool)
                    .await;
                }
            }
            migrator.run(&pool).await?;
        } else {
            return Err(e.into());
        }
    }
    ensure_settings_legacy_columns(&pool).await;
    record_current_app_version(&pool).await?;

    if let Err(err) = stale_data_cleanup(&pool).await {
        tracing::warn!(
            "Failed to clean up stale data from state database: {err}"
        );
    }

    Ok(pool)
}

async fn open_app_db_pool(db_path: &Path) -> crate::Result<Pool<Sqlite>> {
    let conn_options = SqliteConnectOptions::new()
        .filename(db_path)
        .busy_timeout(Duration::from_secs(30))
        .journal_mode(SqliteJournalMode::Wal)
        .optimize_on_close(true, None)
        .create_if_missing(true);

    Ok(SqlitePoolOptions::new()
        .max_connections(100)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(conn_options)
        .await?)
}

async fn record_current_app_version(pool: &Pool<Sqlite>) -> crate::Result<()> {
    sqlx::query!(
        "
		INSERT INTO app_metadata (key, value, updated_at)
		VALUES ('app_version', ?, unixepoch())
		ON CONFLICT(key) DO UPDATE SET
			value = excluded.value,
			updated_at = excluded.updated_at
		",
        env!("CARGO_PKG_VERSION"),
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Cleans up data from the database that is no longer referenced, but must be
/// kept around for a little while to allow users to recover from accidental
/// deletions.
async fn stale_data_cleanup(pool: &Pool<Sqlite>) -> crate::Result<()> {
    let mut tx = pool.begin().await?;

    let has_skin_tables = sqlx::query!(
		"SELECT COUNT(*) AS \"count!: i64\" FROM sqlite_master WHERE type = 'table' AND name IN ('custom_minecraft_skins', 'minecraft_users')",
	)
	.fetch_one(&mut *tx)
	.await?
	.count == 2;

    if has_skin_tables {
        sqlx::query!(
			"DELETE FROM custom_minecraft_skins WHERE minecraft_user_uuid NOT IN (SELECT uuid FROM minecraft_users)"
		)
		.execute(&mut *tx)
		.await?;
    }

    tx.commit().await?;

    Ok(())
}

async fn ensure_settings_legacy_columns(pool: &Pool<Sqlite>) {
    const COLUMNS: &[(&str, i64)] = &[
        ("sync_features_across_devices", 1),
        ("show_files_tab_in_instances", 1),
        ("show_worlds_tab_in_instances", 1),
        ("show_screenshots_tab_in_instances", 1),
        ("show_skin_selector_in_sidebar", 1),
        ("show_jump_in", 1),
        ("always_show_copy_details", 0),
        ("hide_installed_modpacks", 0),
        ("advanced_filters_collapsed", 1),
        ("dismissed_photosensitivity_filter_warning", 0),
        ("friends_active_collapsed", 0),
        ("friends_online_collapsed", 0),
        ("friends_offline_collapsed", 1),
        ("friends_pending_collapsed", 1),
        ("refocus_on_game_close", 0),
        ("compact_instance_cards", 0),
        ("show_play_time", 1),
        ("warn_on_unknown_modpacks", 1),
        ("skip_non_essential_warnings", 0),
    ];

    for (name, default_val) in COLUMNS {
        let sql = format!(
            "ALTER TABLE settings ADD COLUMN {name} INTEGER NOT NULL DEFAULT {default_val}"
        );
        let _ = sqlx::query(&sql).execute(pool).await;
    }
}
