use crate::Result;
use crate::api::jre;
use crate::event::emit::{emit_instance, emit_loading, init_loading};
use crate::event::{InstancePayloadType, LoadingBarId, LoadingBarType};
use crate::install::{InstallPhaseDetails, InstallPhaseId, InstallProgress, InstallProgressReporter};
use crate::launcher::download;
use crate::state::{
    ContentSet, Credentials, Instance, InstanceInstallStage, InstanceLaunchContext,
    ProcessMetadata, State, WindowSize,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

const DEFAULT_GAME_VERSION: &str = "26.3";
const FALLBACK_HORIZON_TAG: &str = "v0.2.97.1";
const FALLBACK_HORIZON_URL: &str =
    "https://github.com/gerdaroot/Horizon-Offline-Launcher/releases/download/v0.2.97.1/horizon-windows-x64.zip";
const FALLBACK_ONESHOT_TAG: &str = "oneshot-33d4beb63149ab2e";
const FALLBACK_ONESHOT_URL: &str =
    "https://github.com/A22D3THLEE/oneshot-horizon-builds/releases/download/oneshot-33d4beb63149ab2e/horizon-windows-x64.zip";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonVersion {
    pub id: String,
    pub label: String,
    pub game_version: String,
    pub download_url: String,
    pub stable: bool,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    prerelease: bool,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct PrepareLaunchApi {
    minecraft: Option<String>,
    java_major: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct ResearchLock {
    minecraft: Option<ResearchLockMinecraft>,
}

#[derive(Debug, Deserialize)]
struct ResearchLockMinecraft {
    version: Option<String>,
    manifest_sha1: Option<String>,
    java_major: Option<u32>,
}

fn target_asset_name() -> &'static str {
    if cfg!(target_os = "windows") {
        if cfg!(target_arch = "aarch64") {
            "horizon-windows-arm64.zip"
        } else {
            "horizon-windows-x64.zip"
        }
    } else if cfg!(target_os = "macos") {
        "horizon-macos-arm64.zip"
    } else {
        "horizon-linux-x86_64.tar.gz"
    }
}

fn fallback_versions() -> Vec<HorizonVersion> {
    vec![
        HorizonVersion {
            id: FALLBACK_HORIZON_TAG.to_string(),
            label: "0.2.97.1 (Offline)".to_string(),
            game_version: DEFAULT_GAME_VERSION.to_string(),
            download_url: FALLBACK_HORIZON_URL.to_string(),
            stable: true,
        },
        HorizonVersion {
            id: FALLBACK_ONESHOT_TAG.to_string(),
            label: "0.2.97 + Oneshot".to_string(),
            game_version: DEFAULT_GAME_VERSION.to_string(),
            download_url: FALLBACK_ONESHOT_URL.to_string(),
            stable: true,
        },
    ]
}

async fn fetch_repo_horizon_releases(
    client: &reqwest::Client,
    repo: &str,
    suffix: &str,
) -> Vec<HorizonVersion> {
    let url = format!("https://api.github.com/repos/{repo}/releases?per_page=10");
    let Ok(resp) = client.get(&url).send().await else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(releases) = resp.json::<Vec<GithubRelease>>().await else {
        return Vec::new();
    };

    let asset_name = target_asset_name();
    let mut out = Vec::new();
    for rel in releases {
        let Some(asset) = rel.assets.iter().find(|a| a.name == asset_name) else {
            continue;
        };
        let raw_name = rel
            .name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&rel.tag_name);
        let label = format!("{raw_name} ({suffix})");
        out.push(HorizonVersion {
            id: rel.tag_name,
            label,
            game_version: DEFAULT_GAME_VERSION.to_string(),
            download_url: asset.browser_download_url.clone(),
            stable: !rel.prerelease,
        });
    }
    out
}

pub async fn fetch_horizon_versions() -> Result<Vec<HorizonVersion>> {
    let client = reqwest::Client::builder()
        .user_agent("bedringh-launcher/1.0")
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .unwrap_or_default();

    let (offline_list, oneshot_list) = tokio::join!(
        fetch_repo_horizon_releases(&client, "gerdaroot/Horizon-Offline-Launcher", "Offline"),
        fetch_repo_horizon_releases(&client, "A22D3THLEE/oneshot-horizon-builds", "Oneshot"),
    );

    let mut combined = Vec::new();
    combined.extend(offline_list);
    combined.extend(oneshot_list);

    if combined.is_empty() {
        return Ok(fallback_versions());
    }

    Ok(combined)
}

fn find_java_in_meta(metadata_dir: &Path, major: u32) -> Option<PathBuf> {
    let java_dir = metadata_dir.join("java_versions");
    let entries = std::fs::read_dir(java_dir).ok()?;
    let ver_str = major.to_string();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name()?.to_string_lossy();
        if name.contains(&format!("zulu{ver_str}"))
            || name.contains(&format!("jre{ver_str}"))
            || name.contains(&format!("jdk-{ver_str}"))
            || name.contains(&format!("-{ver_str}."))
        {
            let exe = path
                .join("bin")
                .join(if cfg!(windows) { "java.exe" } else { "java" });
            if exe.exists() {
                return Some(exe);
            }
        }
    }
    None
}

fn find_file_recursive(dir: &Path, filename: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if path.file_name().and_then(|n| n.to_str()) == Some(filename) {
                return Some(path);
            }
        } else if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, filename) {
                return Some(found);
            }
        }
    }
    None
}

fn sanitize_dir_segment(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn client_exe_name() -> &'static str {
    if cfg!(windows) {
        "horizon-client.exe"
    } else {
        "horizon-client"
    }
}

fn prepare_exe_name() -> &'static str {
    if cfg!(windows) {
        "horizon-prepare.exe"
    } else {
        "horizon-prepare"
    }
}

async fn resolve_selected_version(loader_version: Option<&str>) -> HorizonVersion {
    let versions = fetch_horizon_versions()
        .await
        .unwrap_or_else(|_| fallback_versions());
    if let Some(wanted) = loader_version.filter(|s| !s.trim().is_empty() && *s != "latest") {
        if let Some(found) = versions.iter().find(|v| v.id == wanted || v.label == wanted) {
            return found.clone();
        }
    }
    versions
        .into_iter()
        .next()
        .unwrap_or_else(|| fallback_versions().remove(0))
}

async fn download_and_extract_horizon(
    url: &str,
    dest_dir: &Path,
    loading_bar: Option<&LoadingBarId>,
    reporter: Option<&InstallProgressReporter>,
    phase_details: &InstallPhaseDetails,
) -> Result<()> {
    fs::create_dir_all(dest_dir).await?;
    let archive_path = dest_dir.join("horizon-package.zip");

    let client = reqwest::Client::builder()
        .user_agent("bedringh-launcher/1.0")
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .unwrap_or_default();

    let mut last_err: Option<crate::Error> = None;
    for attempt in 1..=3 {
        let resp = match client.get(url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                last_err = Some(
                    crate::ErrorKind::LauncherError(format!(
                        "Не удалось скачать Horizon ({}): HTTP {}",
                        url,
                        r.status()
                    ))
                    .into(),
                );
                if attempt < 3 {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
                continue;
            }
            Err(e) => {
                last_err = Some(e.into());
                if attempt < 3 {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
                continue;
            }
        };

        let total_bytes = resp.content_length().unwrap_or(0);
        let mut downloaded: u64 = 0;
        let mut file = fs::File::create(&archive_path).await?;
        let mut stream = resp.bytes_stream();
        use futures::StreamExt;
        let mut last_percent: u64 = 0;
        let mut stream_err: Option<crate::Error> = None;

        while let Some(chunk) = stream.next().await {
            match chunk {
                Ok(bytes) => {
                    file.write_all(&bytes).await?;
                    downloaded += bytes.len() as u64;

                    if total_bytes > 0 {
                        let pct = ((downloaded * 45) / total_bytes).min(45);
                        if pct != last_percent {
                            last_percent = pct;
                            if let Some(bar) = loading_bar {
                                let _ = emit_loading(bar, pct as f64, Some("Downloading Horizon..."));
                            }
                            if let Some(rep) = reporter {
                                let _ = rep
                                    .update(
                                        InstallPhaseId::DownloadingMinecraft,
                                        Some(InstallProgress {
                                            current: downloaded,
                                            total: total_bytes,
                                            secondary: None,
                                        }),
                                        phase_details.clone(),
                                    )
                                    .await;
                            }
                        }
                    }
                }
                Err(e) => {
                    stream_err = Some(e.into());
                    break;
                }
            }
        }

        if let Some(err) = stream_err {
            drop(file);
            let _ = fs::remove_file(&archive_path).await;
            last_err = Some(err);
            if attempt < 3 {
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }
            continue;
        }

        file.flush().await?;
        drop(file);
        last_err = None;
        break;
    }

    if let Some(err) = last_err {
        return Err(err);
    }

    if let Some(bar) = loading_bar {
        let _ = emit_loading(bar, 48.0, Some("Extracting Horizon..."));
    }

    let archive_clone = archive_path.clone();
    let dest_clone = dest_dir.to_path_buf();
    tokio::task::spawn_blocking(move || -> std::result::Result<(), String> {
        let f = std::fs::File::open(&archive_clone).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let out_path = dest_clone.join(rel_path);
            if entry.is_dir() {
                std::fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
            } else {
                if let Some(parent) = out_path.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                let mut outfile = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut outfile).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| crate::ErrorKind::LauncherError(format!("Extract task panicked: {e}")))?
    .map_err(|e| crate::ErrorKind::LauncherError(format!("Failed to extract Horizon: {e}")))?;

    let _ = fs::remove_file(&archive_path).await;
    Ok(())
}

async fn check_resources_ready(prepare_exe: &Path, resources_dir: &Path) -> bool {
    let mut cmd = Command::new(prepare_exe);
    cmd.arg("--check").arg("--output").arg(resources_dir);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    matches!(cmd.status().await, Ok(status) if status.success())
}

async fn query_prepare_info(prepare_exe: &Path) -> Option<PrepareLaunchApi> {
    let mut cmd = Command::new(prepare_exe);
    cmd.arg("--launch-api");
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().await.ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice::<PrepareLaunchApi>(&out.stdout).ok()
}

async fn ensure_pinned_manifest(
    state: &State,
    horizon_root: &Path,
    default_version: &str,
) -> Result<(String, Option<u32>)> {
    let lock_path = horizon_root.join("research-lock.json");
    let Ok(raw) = fs::read_to_string(&lock_path).await else {
        return Ok((default_version.to_string(), None));
    };
    let Ok(lock) = serde_json::from_str::<ResearchLock>(&raw) else {
        return Ok((default_version.to_string(), None));
    };
    let Some(mc) = lock.minecraft else {
        return Ok((default_version.to_string(), None));
    };

    let version = mc.version.unwrap_or_else(|| default_version.to_string());
    if let Some(sha1) = mc.manifest_sha1 {
        let dest = horizon_root
            .join(".local")
            .join("minecraft")
            .join(&version)
            .join("manifest.json");
        if !dest.exists() {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).await?;
            }
            let url = format!(
                "https://piston-meta.mojang.com/v1/packages/{}/{}.json",
                sha1, version
            );
            let bytes = crate::util::fetch::fetch(
                &url,
                Some(&sha1),
                None,
                None,
                &state.fetch_semaphore,
                &state.pool,
            )
            .await?;
            fs::write(&dest, &bytes).await?;
        }
    }

    Ok((version, mc.java_major))
}

fn rule_allows_current_os(lib: &serde_json::Value) -> bool {
    let Some(rules) = lib.get("rules").and_then(|r| r.as_array()) else {
        return true;
    };
    let current_os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    };
    let mut allowed = false;
    for rule in rules {
        let action = rule.get("action").and_then(|a| a.as_str()).unwrap_or("");
        let matches = if let Some(os) = rule.get("os") {
            let name_ok = os
                .get("name")
                .and_then(|n| n.as_str())
                .map(|n| n == current_os)
                .unwrap_or(true);
            let arch_ok = os
                .get("arch")
                .and_then(|a| a.as_str())
                .map(|a| {
                    if cfg!(target_arch = "aarch64") {
                        a == "arm64" || a == "aarch64"
                    } else {
                        a == "x86_64" || a == "x64" || a == "x86"
                    }
                })
                .unwrap_or(true);
            name_ok && arch_ok
        } else {
            true
        };
        if matches {
            allowed = action == "allow";
        }
    }
    allowed
}

async fn ensure_pinned_manifest_files(
    state: &State,
    pinned_manifest_path: &Path,
    mc_version: &str,
) -> Result<()> {
    let Ok(bytes) = fs::read(pinned_manifest_path).await else {
        return Ok(());
    };
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Ok(());
    };

    // 1. Ensure meta/versions/<ver>/<ver>.json matches pinned manifest
    let meta_ver_dir = state.directories.version_dir(mc_version);
    fs::create_dir_all(&meta_ver_dir).await?;
    let meta_ver_json = meta_ver_dir.join(format!("{mc_version}.json"));
    let _ = fs::write(&meta_ver_json, &bytes).await;

    // 2. Ensure meta/versions/<ver>/<ver>.jar exists
    let client_jar = meta_ver_dir.join(format!("{mc_version}.jar"));
    if !client_jar.exists() {
        if let Some(client_dl) = json.pointer("/downloads/client") {
            if let Some(url) = client_dl.get("url").and_then(|u| u.as_str()) {
                let sha1 = client_dl.get("sha1").and_then(|s| s.as_str());
                let data = crate::util::fetch::fetch(
                    url,
                    sha1,
                    None,
                    None,
                    &state.fetch_semaphore,
                    &state.pool,
                )
                .await?;
                fs::write(&client_jar, &data).await?;
            }
        }
    }

    // 3. Ensure pinned assetIndex (e.g. 34.json) matches pinned sha1
    if let Some(ai) = json.get("assetIndex") {
        if let (Some(id), Some(url), Some(sha1)) = (
            ai.get("id").and_then(|v| v.as_str()),
            ai.get("url").and_then(|v| v.as_str()),
            ai.get("sha1").and_then(|v| v.as_str()),
        ) {
            let idx_dir = state.directories.assets_index_dir();
            fs::create_dir_all(&idx_dir).await?;
            let idx_path = idx_dir.join(format!("{id}.json"));
            let data = crate::util::fetch::fetch(
                url,
                Some(sha1),
                None,
                None,
                &state.fetch_semaphore,
                &state.pool,
            )
            .await?;
            fs::write(&idx_path, &data).await?;
        }
    }

    // 4. Ensure all libraries required by pinned manifest for the current OS exist in meta/libraries
    let libs_dir = state.directories.libraries_dir();
    if let Some(libs) = json.get("libraries").and_then(|l| l.as_array()) {
        for lib in libs {
            if !rule_allows_current_os(lib) {
                continue;
            }
            let Some(art) = lib.pointer("/downloads/artifact") else {
                continue;
            };
            let (Some(rel_path), Some(url)) = (
                art.get("path").and_then(|p| p.as_str()),
                art.get("url").and_then(|u| u.as_str()),
            ) else {
                continue;
            };
            let dest = libs_dir.join(rel_path);
            if dest.exists() {
                continue;
            }
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).await?;
            }
            let sha1 = art.get("sha1").and_then(|s| s.as_str());
            let data = crate::util::fetch::fetch(
                url,
                sha1,
                None,
                None,
                &state.fetch_semaphore,
                &state.pool,
            )
            .await?;
            fs::write(&dest, &data).await?;
        }
    }

    Ok(())
}

async fn ensure_server_jar(
    state: &State,
    version_info: &daedalus::minecraft::VersionInfo,
) -> Result<Option<PathBuf>> {
    let Some(server_dl) = version_info
        .downloads
        .get(&daedalus::minecraft::DownloadType::Server)
    else {
        return Ok(None);
    };

    let server_jar = state
        .directories
        .version_dir(&version_info.id)
        .join("server.jar");
    if server_jar.exists() {
        return Ok(Some(server_jar));
    }

    if let Some(parent) = server_jar.parent() {
        fs::create_dir_all(parent).await?;
    }

    let bytes = crate::util::fetch::fetch(
        &server_dl.url,
        Some(&server_dl.sha1),
        None,
        None,
        &state.fetch_semaphore,
        &state.pool,
    )
    .await?;
    fs::write(&server_jar, &bytes).await?;
    Ok(Some(server_jar))
}

async fn ensure_vc_redist_on_windows(caches_dir: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        let vcruntime = PathBuf::from(&sys_root).join("System32").join("vcruntime140.dll");
        let msvcp = PathBuf::from(&sys_root).join("System32").join("msvcp140.dll");
        if vcruntime.exists() && msvcp.exists() {
            return Ok(());
        }

        let redist_dir = caches_dir.join("horizon");
        fs::create_dir_all(&redist_dir).await?;
        let installer_path = redist_dir.join("vc_redist.x64.exe");

        if !installer_path.exists() {
            let client = reqwest::Client::builder()
                .user_agent("bedringh-launcher/1.0")
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .unwrap_or_default();
            let resp = client
                .get("https://aka.ms/vs/17/release/vc_redist.x64.exe")
                .send()
                .await?;
            if !resp.status().is_success() {
                return Err(crate::ErrorKind::LauncherError(format!(
                    "Не удалось скачать Visual C++ Redistributable: HTTP {}",
                    resp.status()
                ))
                .into());
            }
            let bytes = resp.bytes().await?;
            fs::write(&installer_path, &bytes).await?;
        }

        let mut cmd = Command::new(&installer_path);
        cmd.args(["/install", "/quiet", "/norestart"]);
        cmd.creation_flags(0x0800_0000);
        let status = cmd.status().await.map_err(|e| {
            crate::ErrorKind::LauncherError(format!(
                "Не удалось установить Visual C++ Redistributable (нужен для Horizon): {e}"
            ))
        })?;
        // 0 = success, 3010 = reboot required, 1638 = newer version already installed
        if !matches!(status.code(), Some(0) | Some(3010) | Some(1638)) {
            return Err(crate::ErrorKind::LauncherError(format!(
                "Ошибка установки Visual C++ Redistributable (код {:?}). Установите vc_redist.x64.exe вручную.",
                status.code()
            ))
            .into());
        }
    }
    #[cfg(not(windows))]
    let _ = caches_dir;
    Ok(())
}

async fn run_horizon_prepare(
    prepare_exe: &Path,
    server_jar: Option<&Path>,
    mc_dir: &Path,
    horizon_root: &Path,
    java_home: Option<&Path>,
) -> Result<()> {
    let mut cmd = Command::new(prepare_exe);
    cmd.current_dir(horizon_root)
        .arg("--prepare")
        .arg("--minecraft-dir")
        .arg(mc_dir)
        .arg("--root")
        .arg(horizon_root);

    if let Some(sj) = server_jar {
        cmd.arg("--server-jar").arg(sj);
    }
    if let Some(jh) = java_home {
        cmd.env("JAVA_HOME", jh);
        let java_bin = jh.join("bin");
        let old_path = std::env::var("PATH").unwrap_or_default();
        let sep = if cfg!(windows) { ";" } else { ":" };
        cmd.env("PATH", format!("{}{}{}", java_bin.to_string_lossy(), sep, old_path));
    }
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    let output = cmd.output().await.map_err(|e| {
        crate::ErrorKind::LauncherError(format!("Не удалось запустить horizon-prepare: {e}"))
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("exit code {:?}", output.status.code())
        };
        return Err(crate::ErrorKind::LauncherError(format!(
            "Ошибка подготовки ресурсов Horizon: {detail}"
        ))
        .into());
    }
    Ok(())
}

async fn try_prepare_horizon_sounds(
    prepare_exe: &Path,
    mc_dir: &Path,
    horizon_root: &Path,
    java_home: Option<&Path>,
) {
    let mut cmd = Command::new(prepare_exe);
    cmd.current_dir(horizon_root)
        .arg("sounds")
        .arg("--minecraft-dir")
        .arg(mc_dir)
        .arg("--root")
        .arg(horizon_root);
    if let Some(jh) = java_home {
        cmd.env("JAVA_HOME", jh);
        let java_bin = jh.join("bin");
        let old_path = std::env::var("PATH").unwrap_or_default();
        let sep = if cfg!(windows) { ";" } else { ":" };
        cmd.env("PATH", format!("{}{}{}", java_bin.to_string_lossy(), sep, old_path));
    }
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let _ = cmd.status().await;
}

pub async fn install_horizon(
    state: &State,
    instance: &Instance,
    content_set: &ContentSet,
    loading_bar: Option<&LoadingBarId>,
    reporter: Option<&InstallProgressReporter>,
    phase_details: &InstallPhaseDetails,
) -> Result<()> {
    let dummy_bar;
    let effective_bar = if let Some(bar) = loading_bar {
        Some(bar)
    } else {
        dummy_bar = init_loading(
            LoadingBarType::MinecraftDownload {
                instance_name: instance.name.clone(),
                instance_id: instance.id.clone(),
            },
            100.0,
            "Installing Horizon",
        )
        .await?;
        Some(&dummy_bar)
    };

    if let Some(rep) = reporter {
        let _ = rep
            .update(
                InstallPhaseId::DownloadingMinecraft,
                None,
                phase_details.clone(),
            )
            .await;
    }

    let selected = resolve_selected_version(content_set.loader_version.as_deref()).await;
    let build_dir = state
        .directories
        .caches_dir()
        .join("horizon")
        .join("builds")
        .join(sanitize_dir_segment(&selected.id));

    if find_file_recursive(&build_dir, client_exe_name()).is_none() {
        download_and_extract_horizon(
            &selected.download_url,
            &build_dir,
            effective_bar,
            reporter,
            phase_details,
        )
        .await?;
    }

    let client_exe = find_file_recursive(&build_dir, client_exe_name()).ok_or_else(|| {
        crate::ErrorKind::LauncherError(format!(
            "В архиве Horizon не найден {}",
            client_exe_name()
        ))
    })?;
    let prepare_exe = find_file_recursive(&build_dir, prepare_exe_name());

    let mc_version = if content_set.game_version.trim().is_empty() {
        DEFAULT_GAME_VERSION.to_string()
    } else {
        content_set.game_version.clone()
    };

    if let Some(prep) = &prepare_exe {
        ensure_vc_redist_on_windows(&state.directories.caches_dir()).await?;

        let horizon_root = prep.parent().unwrap_or(&build_dir);
        let (lock_mc_version, lock_java_major) =
            ensure_pinned_manifest(state, horizon_root, &mc_version).await?;
        let info = query_prepare_info(prep).await;
        let prep_mc_version = info
            .as_ref()
            .and_then(|i| i.minecraft.clone())
            .unwrap_or(lock_mc_version);
        let resources_dir = horizon_root
            .join(".local")
            .join("horizon-client")
            .join(&prep_mc_version);

        let resources_ready = resources_dir.join("asset-index.json").exists()
            || resources_dir.join(".horizon-prepare.lock").exists()
            || check_resources_ready(prep, &resources_dir).await;

        if !resources_ready {
            if let Some(bar) = effective_bar {
                let _ = emit_loading(bar, 55.0, Some("Downloading Minecraft 26.3 assets..."));
            }

            let pinned_manifest = horizon_root
                .join(".local")
                .join("minecraft")
                .join(&prep_mc_version)
                .join("manifest.json");

            let (minecraft, version_index) =
                crate::launcher::resolve_minecraft_manifest(&prep_mc_version, state).await?;
            let version = &minecraft.versions[version_index];
            let mut version_info =
                download::download_version_info(state, version, None, None, None, None).await?;
            if pinned_manifest.exists() {
                if let Ok(pinned_bytes) = fs::read(&pinned_manifest).await {
                    if let Ok(pinned_info) =
                        serde_json::from_slice::<daedalus::minecraft::VersionInfo>(&pinned_bytes)
                    {
                        version_info = pinned_info;
                    }
                }
            }
            download::download_minecraft(
                state,
                &version_info,
                effective_bar,
                std::env::consts::ARCH,
                false,
                false,
                reporter.cloned(),
                phase_details.clone(),
            )
            .await?;

            if pinned_manifest.exists() {
                ensure_pinned_manifest_files(state, &pinned_manifest, &prep_mc_version).await?;
            }

            let server_jar = ensure_server_jar(state, &version_info).await?;
            let mc_dir = state.directories.metadata_dir();

            let java_major = info
                .as_ref()
                .and_then(|i| i.java_major)
                .or(lock_java_major)
                .unwrap_or(25);
            let java_bin = match find_java_in_meta(&state.directories.metadata_dir(), java_major) {
                Some(path) => path,
                None => jre::auto_install_java(java_major).await?,
            };
            let java_home = java_bin
                .parent()
                .and_then(|p| p.parent())
                .map(|p| p.to_path_buf())
                .ok_or_else(|| {
                    crate::ErrorKind::LauncherError(format!(
                        "Не удалось определить JAVA_HOME из {:?}",
                        java_bin
                    ))
                })?;

            if let Some(bar) = effective_bar {
                let _ = emit_loading(bar, 75.0, Some("Preparing Horizon resources..."));
            }

            run_horizon_prepare(
                prep,
                server_jar.as_deref(),
                &mc_dir,
                horizon_root,
                Some(&java_home),
            )
            .await?;

            try_prepare_horizon_sounds(prep, &mc_dir, horizon_root, Some(&java_home)).await;
        }
    }

    let _ = client_exe;

    crate::state::instances::commands::set_instance_install_stage(
        &instance.id,
        InstanceInstallStage::Installed,
        &state.pool,
    )
    .await?;
    emit_instance(&instance.id, InstancePayloadType::Edited).await?;

    if let Some(rep) = reporter {
        let _ = rep
            .update(InstallPhaseId::Finalizing, None, phase_details.clone())
            .await;
    }
    if let Some(bar) = effective_bar {
        let _ = emit_loading(bar, 100.0, Some("Finished installing Horizon"));
    }

    Ok(())
}

pub async fn launch_horizon(context: &InstanceLaunchContext) -> Result<ProcessMetadata> {
    let state = State::get().await?;
    let instance = &context.instance;
    let content_set = &context.applied_content_set;
    let instance_path =
        crate::api::instance::get_full_path_by_path(&instance.path).await?;

    let (build_id, build_label) = match content_set
        .loader_version
        .as_deref()
        .filter(|s| !s.trim().is_empty() && *s != "latest")
    {
        Some(ver) => {
            let local_dir = state
                .directories
                .caches_dir()
                .join("horizon")
                .join("builds")
                .join(sanitize_dir_segment(ver));
            if find_file_recursive(&local_dir, client_exe_name()).is_some() {
                (ver.to_string(), ver.to_string())
            } else {
                let selected = resolve_selected_version(Some(ver)).await;
                (selected.id, selected.label)
            }
        }
        None => {
            let selected = resolve_selected_version(None).await;
            (selected.id, selected.label)
        }
    };
    let build_dir = state
        .directories
        .caches_dir()
        .join("horizon")
        .join("builds")
        .join(sanitize_dir_segment(&build_id));

    let mc_version = if content_set.game_version.trim().is_empty() {
        DEFAULT_GAME_VERSION.to_string()
    } else {
        content_set.game_version.clone()
    };

    let mut client_exe_opt = find_file_recursive(&build_dir, client_exe_name());
    let mut resources_dir = client_exe_opt
        .as_ref()
        .and_then(|exe| exe.parent())
        .map(|root| root.join(".local").join("horizon-client").join(&mc_version))
        .unwrap_or_else(|| {
            state
                .directories
                .caches_dir()
                .join("horizon")
                .join("resources")
                .join(&mc_version)
        });

    let prepare_exe_opt = find_file_recursive(&build_dir, prepare_exe_name());
    let resources_ready = if client_exe_opt.is_some() {
        if resources_dir.join("asset-index.json").exists()
            || resources_dir.join(".horizon-prepare.lock").exists()
        {
            true
        } else if let Some(prep) = &prepare_exe_opt {
            check_resources_ready(prep, &resources_dir).await
        } else {
            resources_dir.exists()
        }
    } else {
        false
    };

    if !resources_ready {
        let details = InstallPhaseDetails::Minecraft {
            game_version: mc_version.clone(),
            loader: content_set.loader,
        };
        install_horizon(&state, instance, content_set, None, None, &details).await?;
        client_exe_opt = find_file_recursive(&build_dir, client_exe_name());
        if let Some(root) = client_exe_opt.as_ref().and_then(|exe| exe.parent()) {
            let local_res = root.join(".local").join("horizon-client").join(&mc_version);
            if local_res.exists() {
                resources_dir = local_res;
            }
        }
    }

    let client_exe = client_exe_opt.ok_or_else(|| {
        crate::ErrorKind::LauncherError(format!(
            "Не найден исполняемый файл {}",
            client_exe_name()
        ))
    })?;

    let home_dir = instance_path.join(".horizon");
    fs::create_dir_all(&home_dir).await?;

    let (username, uuid, token) = match Credentials::get_default_credential(&state.pool).await? {
        Some(creds) => (
            creds.offline_profile.name,
            creds.offline_profile.id.simple().to_string(),
            creds.access_token,
        ),
        None => (
            "Player".to_string(),
            "00000000000000000000000000000000".to_string(),
            "offline".to_string(),
        ),
    };

    let session_file = home_dir.join("session.json");
    let session_json = serde_json::json!({
        "name": username,
        "uuid": uuid,
        "access_token": if token.trim().is_empty() { "offline" } else { &token },
        "user_type": "msa"
    });
    fs::write(&session_file, serde_json::to_string(&session_json)?).await?;

    let settings = crate::state::Settings::get(&state.pool).await?;
    let WindowSize(width, height) = context
        .launch_overrides
        .game_resolution
        .unwrap_or(settings.game_resolution);

    let mut command = Command::new(&client_exe);
    command
        .current_dir(&instance_path)
        .arg("--width")
        .arg(width.to_string())
        .arg("--height")
        .arg(height.to_string())
        .arg("--name")
        .arg(&username)
        .arg("--session-file")
        .arg(&session_file);

    if resources_dir.exists() {
        command.arg("--resources").arg(&resources_dir);
    }

    let keep_alive = tempfile::tempdir()?;
    let rpc_server = crate::util::rpc::RpcServerBuilder::new().launch().await?;

    crate::state::emit_legacy_log_pub(
        &instance.id,
        &format!("Launching Horizon ({build_label})..."),
    );

    let process = state
        .process_manager
        .insert_new_bedrock_process(
            &instance.id,
            &instance.path,
            &instance.name,
            command,
            None,
            state.directories.instance_logs_dir(&instance.path),
            false,
            vec![Box::new(keep_alive)],
            rpc_server,
            async |metadata, _, _| {
                crate::state::emit_legacy_log_pub(
                    &metadata.instance_id,
                    "Horizon client launched successfully",
                );
                Ok(())
            },
        )
        .await?;

    Ok(process)
}
