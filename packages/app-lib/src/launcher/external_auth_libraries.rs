use crate::{Result, State};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const GITHUB_RELEASES_URL: &str =
    "https://api.github.com/repos/yushijinhun/authlib-injector/releases?per_page=15";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalAuthProviderMetadata {
    pub id: &'static str,
    pub display_name: &'static str,
    pub icon: &'static str,
    pub library_release_url: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalAuthLibraryState {
    pub provider_id: String,
    pub selected_asset_name: Option<String>,
    pub local_asset_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthlibInjectorReleaseAsset {
    pub name: String,
    pub download_url: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

pub fn get_providers() -> Vec<ExternalAuthProviderMetadata> {
    vec![
        ExternalAuthProviderMetadata {
            id: "elyby",
            display_name: "Ely.by",
            icon: "elyby",
            library_release_url: GITHUB_RELEASES_URL,
        },
        ExternalAuthProviderMetadata {
            id: "offline",
            display_name: "Offline / Local Yggdrasil",
            icon: "offline",
            library_release_url: GITHUB_RELEASES_URL,
        },
    ]
}

fn validate_provider_id(provider_id: &str) -> Result<&'static str> {
    match provider_id {
        "elyby" => Ok("elyby"),
        "offline" => Ok("offline"),
        _ => Err(crate::ErrorKind::InputError(format!(
            "Unknown external auth provider: {provider_id}"
        ))
        .into()),
    }
}

pub fn validate_library_asset_name(asset_name: &str) -> Result<()> {
    let trimmed = asset_name.trim();
    if trimmed.is_empty()
        || trimmed != asset_name
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
        || trimmed.contains("..")
        || !trimmed.to_ascii_lowercase().ends_with(".jar")
    {
        return Err(crate::ErrorKind::InputError(format!(
            "Invalid authlib-injector asset name: {asset_name}"
        ))
        .into());
    }
    Ok(())
}

pub fn injector_dir(libraries_dir: &Path) -> PathBuf {
    libraries_dir
        .join("gg")
        .join("bedringh")
        .join("authlib-injector")
}

pub fn list_local_assets(libraries_dir: &Path) -> Vec<String> {
    let dir = injector_dir(libraries_dir);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
            && validate_library_asset_name(name).is_ok()
            && entry.metadata().is_ok_and(|m| m.len() > 100_000)
        {
            names.push(name.to_string());
        }
    }
    names.sort_by(|a, b| b.cmp(a));
    names
}

pub async fn get_library_states() -> Result<Vec<ExternalAuthLibraryState>> {
    let state = State::get().await?;
    let local_assets = list_local_assets(&state.directories.libraries_dir());
    let mut states = Vec::new();

    for provider in get_providers() {
        let selected: Option<String> = sqlx::query_scalar(
            "SELECT asset_name FROM external_auth_libraries WHERE provider_id = ?",
        )
        .bind(provider.id)
        .fetch_optional(&state.pool)
        .await?;

        states.push(ExternalAuthLibraryState {
            provider_id: provider.id.to_string(),
            selected_asset_name: selected,
            local_asset_names: local_assets.clone(),
        });
    }

    Ok(states)
}

pub async fn select_library(
    provider_id: &str,
    asset_name: Option<&str>,
) -> Result<()> {
    let provider_id = validate_provider_id(provider_id)?;
    let state = State::get().await?;

    if let Some(asset_name) = asset_name {
        validate_library_asset_name(asset_name)?;
        sqlx::query(
            "INSERT INTO external_auth_libraries (provider_id, asset_name)
             VALUES (?, ?)
             ON CONFLICT(provider_id) DO UPDATE SET asset_name = excluded.asset_name",
        )
        .bind(provider_id)
        .bind(asset_name)
        .execute(&state.pool)
        .await?;
    } else {
        sqlx::query("DELETE FROM external_auth_libraries WHERE provider_id = ?")
            .bind(provider_id)
            .execute(&state.pool)
            .await?;
    }

    Ok(())
}

pub async fn list_remote_releases() -> Result<Vec<AuthlibInjectorReleaseAsset>> {
    let client = reqwest::Client::builder()
        .user_agent("Bedringh-Launcher")
        .timeout(std::time::Duration::from_secs(15))
        .build()?;
    let releases: Vec<GitHubRelease> = client
        .get(GITHUB_RELEASES_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let mut assets = Vec::new();
    for release in releases {
        for asset in release.assets {
            let lower = asset.name.to_ascii_lowercase();
            if lower.starts_with("authlib-injector-")
                && lower.ends_with(".jar")
                && validate_library_asset_name(&asset.name).is_ok()
                && !assets
                    .iter()
                    .any(|existing: &AuthlibInjectorReleaseAsset| {
                        existing.name == asset.name
                    })
            {
                assets.push(AuthlibInjectorReleaseAsset {
                    name: asset.name,
                    download_url: asset.browser_download_url,
                });
            }
        }
    }

    Ok(assets)
}

pub async fn install_library(
    provider_id: &str,
    asset_name: &str,
    download_url: &str,
) -> Result<PathBuf> {
    let provider_id = validate_provider_id(provider_id)?;
    validate_library_asset_name(asset_name)?;

    if !download_url.starts_with("https://") {
        return Err(crate::ErrorKind::InputError(
            "authlib-injector download URL must use HTTPS".to_string(),
        )
        .into());
    }

    let state = State::get().await?;
    let dir = injector_dir(&state.directories.libraries_dir());
    tokio::fs::create_dir_all(&dir).await?;

    let target = dir.join(asset_name);
    let temp = dir.join(format!("{asset_name}.tmp"));

    let client = reqwest::Client::builder()
        .user_agent("Bedringh-Launcher")
        .timeout(std::time::Duration::from_secs(30))
        .build()?;
    let bytes = client
        .get(download_url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    if bytes.len() <= 100_000 {
        return Err(crate::ErrorKind::InputError(format!(
            "Downloaded authlib-injector file {} is unexpectedly small ({} bytes)",
            asset_name,
            bytes.len()
        ))
        .into());
    }

    tokio::fs::write(&temp, &bytes).await?;
    tokio::fs::rename(&temp, &target).await?;

    select_library(provider_id, Some(asset_name)).await?;

    Ok(target)
}

pub async fn resolve_authlib_for_provider(
    libraries_dir: &Path,
    provider_id: &str,
    pool: &sqlx::SqlitePool,
) -> Option<PathBuf> {
    if let Ok(Some(asset_name)) = sqlx::query_scalar::<_, String>(
        "SELECT asset_name FROM external_auth_libraries WHERE provider_id = ?",
    )
    .bind(provider_id)
    .fetch_optional(pool)
    .await
        && validate_library_asset_name(&asset_name).is_ok()
    {
        let path = injector_dir(libraries_dir).join(&asset_name);
        if path.is_file()
            && path.metadata().is_ok_and(|m| m.len() > 100_000)
        {
            return Some(path);
        }
    }

    super::bedringh::prepare_bedringh_authlib(libraries_dir)
}
