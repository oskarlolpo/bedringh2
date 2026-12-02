use crate::state::content_store::{FileStorageKind, InstanceFileStorage};
use sqlx::{Row, Sqlite, SqlitePool, Transaction};

pub(crate) async fn instance_storage(
    pool: &SqlitePool,
    instance_id: &str,
) -> crate::Result<Vec<InstanceFileStorage>> {
    let rows = sqlx::query(
        "SELECT binding.file_id, binding.blob_sha512, binding.materialization_kind FROM store_instance_files binding INNER JOIN instance_files file ON file.id = binding.file_id WHERE file.instance_id = ?",
    )
    .bind(instance_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            Ok(InstanceFileStorage {
                file_id: row.try_get("file_id")?,
                blob_sha512: row.try_get("blob_sha512")?,
                storage_kind: row.try_get("materialization_kind")?,
            })
        })
        .collect::<sqlx::Result<Vec<_>>>()?)
}

pub(crate) async fn file_storage(
    pool: &SqlitePool,
    file_id: &str,
) -> crate::Result<Option<InstanceFileStorage>> {
    let row = sqlx::query(
        "SELECT file_id, blob_sha512, materialization_kind FROM store_instance_files WHERE file_id = ?",
    )
    .bind(file_id)
    .fetch_optional(pool)
    .await?;
    row.map(|row| -> sqlx::Result<InstanceFileStorage> {
        Ok(InstanceFileStorage {
            file_id: row.try_get("file_id")?,
            blob_sha512: row.try_get("blob_sha512")?,
            storage_kind: row.try_get("materialization_kind")?,
        })
    })
    .transpose()
    .map_err(Into::into)
}

pub(crate) async fn set_file_storage(
    tx: &mut Transaction<'_, Sqlite>,
    file_id: &str,
    sha512: &str,
    storage_kind: FileStorageKind,
) -> crate::Result<()> {
    sqlx::query(
        "INSERT INTO store_instance_files (file_id, blob_sha512, materialization_kind) VALUES (?, ?, ?) ON CONFLICT(file_id) DO UPDATE SET blob_sha512 = excluded.blob_sha512, materialization_kind = excluded.materialization_kind",
    )
    .bind(file_id)
    .bind(sha512)
    .bind(storage_kind)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn remove_file_storage(
    tx: &mut Transaction<'_, Sqlite>,
    file_id: &str,
) -> crate::Result<()> {
    sqlx::query("DELETE FROM store_instance_files WHERE file_id = ?")
        .bind(file_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(in crate::state::content_store) struct InstalledStorage {
    pub(in crate::state::content_store) blob_sha512: String,
    pub(in crate::state::content_store) materialization_kind: FileStorageKind,
    pub(in crate::state::content_store) size: i64,
}

pub(in crate::state::content_store) async fn installed_storage(
    pool: &SqlitePool,
) -> crate::Result<Vec<InstalledStorage>> {
    let rows = sqlx::query(
        "SELECT binding.blob_sha512, binding.materialization_kind, file.size FROM store_instance_files binding INNER JOIN instance_files file ON file.id = binding.file_id WHERE file.missing = 0",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            Ok(InstalledStorage {
                blob_sha512: row.try_get("blob_sha512")?,
                materialization_kind: row.try_get("materialization_kind")?,
                size: row.try_get("size")?,
            })
        })
        .collect::<sqlx::Result<Vec<_>>>()?)
}
