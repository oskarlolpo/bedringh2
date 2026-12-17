use crate::Result;
use crate::event::emit::{emit_loading, init_loading};
use crate::event::{LoadingBarId, LoadingBarType};
use crate::launcher::horizon;
use crate::launcher::horizon_mods::{self, HorizonInstalledMod};
use crate::state::{Instance, State};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

const COMPILER_VERSION: &str = "0.2.107";
const COMPILER_RELEASE_TAG: &str = "launcher@0.2.107";
const SDK_MIRROR: &str = "https://horizon-mirror.nikitagrimm.de";
const OFFLINE_BASE_TAG: &str = "nightly-2026-11-22-f1bb66f";
const OFFLINE_BUNDLE_URL: &str =
    "https://horizon-mirror.nikitagrimm.de/Horizon-Offline-Windows-x64.zip";

fn compiler_asset_name() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "horizon-launcher-windows-arm64.zip"
    } else {
        "horizon-launcher-windows-x64.zip"
    }
}

fn compiler_expected_sha256() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "0d81f7bc85030e86719b6bd6afc35754d7e470523dd744cb362c891362efc8bd"
    } else {
        "68bcbc1bd32a5913a43988b08a10d9ff2348ab45097a6c241a257c9610e3f465"
    }
}

fn compiler_root(caches_dir: &Path) -> PathBuf {
    caches_dir.join("horizon").join("compiler")
}

pub fn compiler_home(caches_dir: &Path) -> PathBuf {
    compiler_root(caches_dir).join("data")
}

fn compiler_bin_dir(caches_dir: &Path) -> PathBuf {
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    compiler_root(caches_dir).join(format!("{COMPILER_VERSION}-{arch}"))
}

fn compiler_exe_path(caches_dir: &Path) -> PathBuf {
    compiler_bin_dir(caches_dir).join("horizon-launcher.exe")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonNativeModRef {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonNativeStatus {
    pub state: String, // "none" | "not_built" | "outdated" | "up_to_date"
    pub enabled: Vec<HorizonNativeModRef>,
    #[serde(default)]
    pub left_out: Vec<String>,
    pub tag: Option<String>,
    pub client_exe: Option<String>,
    pub compiler_installed: bool,
}

#[derive(Debug, Deserialize)]
struct NativeModsJson {
    #[serde(default)]
    base: String,
    #[serde(default)]
    mods: Vec<NativeModsJsonEntry>,
    #[serde(default)]
    left_out: Vec<NativeModsJsonEntry>,
}

#[derive(Debug, Deserialize)]
struct NativeModsJsonEntry {
    #[serde(default)]
    id: String,
    #[serde(default)]
    version: String,
}

fn normalize_mod_set(mods: &[HorizonNativeModRef]) -> BTreeSet<(String, String)> {
    mods.iter()
        .map(|m| (m.id.clone(), m.version.clone()))
        .collect()
}

fn find_built_tag_client(home: &Path, tag: &str) -> Option<(PathBuf, NativeModsJson)> {
    if tag.is_empty() || !tag.starts_with("native-") {
        return None;
    }
    let dir = home.join("versions").join(tag);
    let exe = dir.join("horizon-client.exe");
    if !exe.exists() {
        return None;
    }
    let meta_raw = std::fs::read_to_string(dir.join("native-mods.json")).ok()?;
    let meta = serde_json::from_str::<NativeModsJson>(&meta_raw).ok()?;
    Some((exe, meta))
}

fn read_saved_native_tag(instance_dir: &Path) -> Option<String> {
    let p = instance_dir.join(".horizon").join("native-tag.txt");
    std::fs::read_to_string(p)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn write_saved_native_tag(instance_dir: &Path, tag: &str) {
    let dir = instance_dir.join(".horizon");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("native-tag.txt"), tag);
}

fn matches_enabled_mods(meta: &NativeModsJson, wanted: &BTreeSet<(String, String)>) -> bool {
    if meta.base != OFFLINE_BASE_TAG || meta.mods.is_empty() {
        return false;
    }
    let combined: BTreeSet<(String, String)> = meta
        .mods
        .iter()
        .chain(meta.left_out.iter())
        .map(|m| (m.id.clone(), m.version.clone()))
        .collect();
    &combined == wanted
}

fn format_left_out(meta: &NativeModsJson) -> Vec<String> {
    meta.left_out
        .iter()
        .map(|m| {
            if m.version.is_empty() {
                m.id.clone()
            } else {
                format!("{} ({})", m.id, m.version)
            }
        })
        .collect()
}

fn find_matching_built_client(
    home: &Path,
    enabled: &[HorizonNativeModRef],
) -> Option<(String, PathBuf, Vec<String>)> {
    let wanted = normalize_mod_set(enabled);
    if wanted.is_empty() {
        return None;
    }
    let versions_dir = home.join("versions");
    let entries = std::fs::read_dir(versions_dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("native-") {
            continue;
        }
        if let Some((exe, meta)) = find_built_tag_client(home, &name) {
            if matches_enabled_mods(&meta, &wanted) {
                let left_out = format_left_out(&meta);
                return Some((name, exe, left_out));
            }
        }
    }
    None
}

pub async fn get_native_status(
    state: &State,
    instance_path: &str,
) -> Result<HorizonNativeStatus> {
    let instance_dir = horizon_mods::resolve_instance_dir(instance_path).await?;
    let installed = horizon_mods::list_installed_mods(instance_path).await?;
    let enabled_mods: Vec<HorizonInstalledMod> = installed
        .into_iter()
        .filter(|m| m.enabled && m.has_native_code)
        .collect();
    let enabled_refs: Vec<HorizonNativeModRef> = enabled_mods
        .iter()
        .map(|m| HorizonNativeModRef {
            id: m.id.clone(),
            version: m.version.clone(),
        })
        .collect();

    let caches_dir = state.directories.caches_dir();
    let home = compiler_home(&caches_dir);
    let compiler_installed = compiler_exe_path(&caches_dir).exists();

    if enabled_refs.is_empty() {
        return Ok(HorizonNativeStatus {
            state: "none".to_string(),
            enabled: Vec::new(),
            left_out: Vec::new(),
            tag: None,
            client_exe: None,
            compiler_installed,
        });
    }

    let wanted = normalize_mod_set(&enabled_refs);
    if let Some(saved_tag) = read_saved_native_tag(&instance_dir) {
        if let Some((exe, meta)) = find_built_tag_client(&home, &saved_tag) {
            if matches_enabled_mods(&meta, &wanted) {
                let left_out = format_left_out(&meta);
                return Ok(HorizonNativeStatus {
                    state: "up_to_date".to_string(),
                    enabled: enabled_refs,
                    left_out,
                    tag: Some(saved_tag),
                    client_exe: Some(exe.to_string_lossy().to_string()),
                    compiler_installed,
                });
            }
        }
    }

    if let Some((matched_tag, exe, left_out)) = find_matching_built_client(&home, &enabled_refs) {
        write_saved_native_tag(&instance_dir, &matched_tag);
        return Ok(HorizonNativeStatus {
            state: "up_to_date".to_string(),
            enabled: enabled_refs,
            left_out,
            tag: Some(matched_tag),
            client_exe: Some(exe.to_string_lossy().to_string()),
            compiler_installed,
        });
    }

    let has_any_build = read_saved_native_tag(&instance_dir)
        .and_then(|t| find_built_tag_client(&home, &t))
        .is_some();

    Ok(HorizonNativeStatus {
        state: if has_any_build {
            "outdated".to_string()
        } else {
            "not_built".to_string()
        },
        enabled: enabled_refs,
        left_out: Vec::new(),
        tag: None,
        client_exe: None,
        compiler_installed,
    })
}

async fn ensure_compiler_exe(caches_dir: &Path, loading_bar: Option<&LoadingBarId>) -> Result<PathBuf> {
    let exe = compiler_exe_path(caches_dir);
    if exe.exists() {
        return Ok(exe);
    }

    if let Some(bar) = loading_bar {
        let _ = emit_loading(bar, 10.0, Some("Загрузка компилятора Horizon..."));
    }

    let asset = compiler_asset_name();
    let encoded_tag = COMPILER_RELEASE_TAG.replace('@', "%40");
    let urls = [
        format!(
            "https://master.dl.sourceforge.net/project/horizon-rust.mirror/{encoded_tag}/{asset}"
        ),
        format!(
            "https://github.com/horizon-rust/horizon/releases/download/{COMPILER_RELEASE_TAG}/{asset}"
        ),
    ];

    let client = reqwest::Client::builder()
        .user_agent("bedringh-launcher/1.0")
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(240))
        .build()
        .unwrap_or_default();

    let mut downloaded: Option<Vec<u8>> = None;
    let mut last_err = String::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(b) => {
                    let hash = format!("{:x}", Sha256::digest(&b));
                    if hash.eq_ignore_ascii_case(compiler_expected_sha256()) {
                        downloaded = Some(b.to_vec());
                        break;
                    } else {
                        last_err = format!("SHA-256 не совпал ({hash})");
                    }
                }
                Err(e) => last_err = e.to_string(),
            },
            Ok(resp) => last_err = format!("HTTP {}", resp.status()),
            Err(e) => last_err = e.to_string(),
        }
    }

    let bytes = downloaded.ok_or_else(|| {
        crate::ErrorKind::LauncherError(format!(
            "Не удалось загрузить компилятор Horizon (horizon-launcher.exe): {last_err}"
        ))
    })?;

    let bin_dir = compiler_bin_dir(caches_dir);
    let tmp_dir = compiler_root(caches_dir).join(".unpack-compiler");
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir).await;
    }
    fs::create_dir_all(&tmp_dir).await?;

    let tmp_clone = tmp_dir.clone();
    tokio::task::spawn_blocking(move || -> std::result::Result<(), String> {
        let mut zip =
            zip::ZipArchive::new(std::io::Cursor::new(&bytes)).map_err(|e| e.to_string())?;
        let mut prefix = String::new();
        for i in 0..zip.len() {
            if let Ok(entry) = zip.by_index(i) {
                if entry.name().ends_with("horizon-launcher.exe") {
                    prefix = entry.name().trim_end_matches("horizon-launcher.exe").to_string();
                    break;
                }
            }
        }
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            let trimmed = rel_str.strip_prefix(&prefix).unwrap_or(&rel_str);
            if trimmed.is_empty() {
                continue;
            }
            let out_path = tmp_clone.join(trimmed);
            if entry.is_dir() {
                std::fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
            } else {
                if let Some(p) = out_path.parent() {
                    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let mut out_file = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| crate::ErrorKind::LauncherError(format!("Unpack compiler panicked: {e}")))?
    .map_err(|e| crate::ErrorKind::LauncherError(format!("Не удалось распаковать компилятор: {e}")))?;

    if !tmp_dir.join("horizon-launcher.exe").exists() {
        let _ = fs::remove_dir_all(&tmp_dir).await;
        return Err(crate::ErrorKind::LauncherError(
            "В архиве компилятора не найден horizon-launcher.exe".to_string(),
        )
        .into());
    }

    if bin_dir.exists() {
        let _ = fs::remove_dir_all(&bin_dir).await;
    }
    if let Some(p) = bin_dir.parent() {
        fs::create_dir_all(p).await?;
    }
    fs::rename(&tmp_dir, &bin_dir).await?;
    Ok(exe)
}

async fn ensure_sdk_base_staged(
    state: &State,
    instance: &Instance,
    loading_bar: Option<&LoadingBarId>,
) -> Result<()> {
    let caches_dir = state.directories.caches_dir();
    let home = compiler_home(&caches_dir);
    let base_dir = home.join("versions").join(OFFLINE_BASE_TAG);
    if base_dir.join(".eternal-prepared").exists()
        && base_dir.join("horizon-client.exe").exists()
    {
        if !base_dir.join(".installed").exists() {
            let _ = fs::write(base_dir.join(".installed"), b"").await;
        }
        return Ok(());
    }

    if let Some(bar) = loading_bar {
        let _ = emit_loading(bar, 25.0, Some("Загрузка SDK-сборки Horizon (2026-11-22)..."));
    }

    // Ensure raw offline Horizon archive is cached under caches/horizon/builds/nightly-2026-11-22-f1bb66f
    let raw_build_dir = caches_dir
        .join("horizon")
        .join("builds")
        .join(OFFLINE_BASE_TAG);
    if !raw_build_dir.join("horizon-client.exe").exists() {
        let client = reqwest::Client::builder()
            .user_agent("bedringh-launcher/1.0")
            .connect_timeout(std::time::Duration::from_secs(20))
            .timeout(std::time::Duration::from_secs(300))
            .build()
            .unwrap_or_default();

        let bundle_zip_path = raw_build_dir.join("bundle.zip");
        fs::create_dir_all(&raw_build_dir).await?;

        let resp = client.get(OFFLINE_BUNDLE_URL).send().await?;
        if !resp.status().is_success() {
            return Err(crate::ErrorKind::LauncherError(format!(
                "Не удалось скачать SDK-сборку Horizon: HTTP {}",
                resp.status()
            ))
            .into());
        }
        let bundle_bytes = resp.bytes().await?;
        fs::write(&bundle_zip_path, &bundle_bytes).await?;

        let raw_clone = raw_build_dir.clone();
        let bpath_clone = bundle_zip_path.clone();
        tokio::task::spawn_blocking(move || -> std::result::Result<(), String> {
            let f = std::fs::File::open(&bpath_clone).map_err(|e| e.to_string())?;
            let mut outer = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
            let inner_name = if cfg!(target_arch = "aarch64") {
                "horizon-windows-arm64.zip"
            } else {
                "horizon-windows-x64.zip"
            };
            let mut inner_bytes = Vec::new();
            let mut found = false;
            for i in 0..outer.len() {
                let mut e = outer.by_index(i).map_err(|e| e.to_string())?;
                if e.name().ends_with(inner_name) {
                    use std::io::Read;
                    e.read_to_end(&mut inner_bytes).map_err(|e| e.to_string())?;
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(format!("В архиве Horizon-Offline не найден {inner_name}"));
            }
            let mut inner =
                zip::ZipArchive::new(std::io::Cursor::new(&inner_bytes)).map_err(|e| e.to_string())?;
            for i in 0..inner.len() {
                let mut entry = inner.by_index(i).map_err(|e| e.to_string())?;
                let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                    continue;
                };
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                let stripped = rel_str
                    .split_once('/')
                    .map(|(_, rest)| rest)
                    .unwrap_or(&rel_str);
                if stripped.is_empty() {
                    continue;
                }
                let out_path = raw_clone.join(stripped);
                if entry.is_dir() {
                    std::fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
                } else {
                    if let Some(p) = out_path.parent() {
                        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                    }
                    let mut out_file =
                        std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
                    std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        })
        .await
        .map_err(|e| crate::ErrorKind::LauncherError(format!("Extract SDK base panicked: {e}")))?
        .map_err(|e| crate::ErrorKind::LauncherError(format!("Ошибка распаковки SDK-сборки: {e}")))?;

        let _ = fs::remove_file(&bundle_zip_path).await;
    }

    // Prepare Minecraft 26.3 resources for this build if missing
    let resources_dir = raw_build_dir.join(".local").join("horizon-client").join("26.3");
    if !resources_dir.join("asset-index.json").exists()
        && !resources_dir.join(".horizon-prepare.lock").exists()
    {
        if let Some(bar) = loading_bar {
            let _ = emit_loading(bar, 40.0, Some("Подготовка ресурсов 26.3 для компилятора..."));
        }
        horizon::prepare_horizon_dir(state, instance, &raw_build_dir, loading_bar).await?;
    }

    if let Some(bar) = loading_bar {
        let _ = emit_loading(bar, 55.0, Some("Копирование базы в компилятор Horizon..."));
    }

    if base_dir.exists() {
        let _ = fs::remove_dir_all(&base_dir).await;
    }
    let work_dir = home.join("versions").join(format!(".base-{OFFLINE_BASE_TAG}"));
    if work_dir.exists() {
        let _ = fs::remove_dir_all(&work_dir).await;
    }
    fs::create_dir_all(&work_dir).await?;

    let raw_clone = raw_build_dir.clone();
    let work_clone = work_dir.clone();
    let res_clone = resources_dir.clone();
    tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
            std::fs::create_dir_all(dst)?;
            for entry in std::fs::read_dir(src)? {
                let entry = entry?;
                let ty = entry.file_type()?;
                let to = dst.join(entry.file_name());
                if ty.is_dir() {
                    copy_dir_recursive(&entry.path(), &to)?;
                } else {
                    std::fs::copy(entry.path(), to)?;
                }
            }
            Ok(())
        }

        for entry in std::fs::read_dir(&raw_clone)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".local" {
                continue;
            }
            let dst = work_clone.join(&name);
            if entry.file_type()?.is_dir() {
                copy_dir_recursive(&entry.path(), &dst)?;
            } else {
                std::fs::copy(entry.path(), dst)?;
            }
        }
        let shared_res = work_clone.join(".local").join("horizon-client").join("26.3");
        copy_dir_recursive(&res_clone, &shared_res)?;
        std::fs::write(work_clone.join(".installed"), b"")?;
        std::fs::write(work_clone.join(".eternal-prepared"), b"")?;
        Ok(())
    })
    .await
    .map_err(|e| crate::ErrorKind::LauncherError(format!("Stage base panicked: {e}")))??;

    if let Some(p) = base_dir.parent() {
        fs::create_dir_all(p).await?;
    }
    fs::rename(&work_dir, &base_dir).await?;
    Ok(())
}

fn stage_native_sources(
    instance_dir: &Path,
    enabled_native: &[HorizonInstalledMod],
) -> Result<tempfile::TempDir> {
    let temp = tempfile::Builder::new()
        .prefix("bedringh-horizon-native-")
        .tempdir()?;
    let root = temp.path();

    for m in enabled_native {
        let src_file = instance_dir.join(&m.folder).join(&m.file_name);
        if !src_file.exists() {
            return Err(crate::ErrorKind::LauncherError(format!(
                "Файл нативного мода не найден: {}",
                src_file.display()
            ))
            .into());
        }
        let dest = root.join(&m.id);
        std::fs::create_dir_all(&dest)?;

        let file = std::fs::File::open(&src_file)?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| {
            crate::ErrorKind::LauncherError(format!(
                "Не удалось открыть архив мода {}: {e}",
                m.file_name
            ))
        })?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| {
                crate::ErrorKind::LauncherError(format!(
                    "Ошибка чтения архива мода {}: {e}",
                    m.file_name
                ))
            })?;
            let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let out_path = dest.join(rel);
            if entry.is_dir() {
                std::fs::create_dir_all(&out_path)?;
            } else {
                if let Some(p) = out_path.parent() {
                    std::fs::create_dir_all(p)?;
                }
                let mut out_file = std::fs::File::create(&out_path)?;
                std::io::copy(&mut entry, &mut out_file)?;
            }
        }

        if !dest.join("horizon-mod.toml").is_file() || !dest.join("Cargo.toml").is_file() {
            return Err(crate::ErrorKind::LauncherError(format!(
                "В нативном моде '{}' отсутствуют horizon-mod.toml или Cargo.toml",
                m.name
            ))
            .into());
        }
    }

    Ok(temp)
}

pub async fn build_native_client(
    state: &State,
    instance: &Instance,
    instance_path: &str,
    loading_bar: Option<&LoadingBarId>,
) -> Result<HorizonNativeStatus> {
    let instance_dir = horizon_mods::resolve_instance_dir(instance_path).await?;
    let installed = horizon_mods::list_installed_mods(instance_path).await?;
    let enabled_native: Vec<HorizonInstalledMod> = installed
        .into_iter()
        .filter(|m| m.enabled && m.has_native_code)
        .collect();

    if enabled_native.is_empty() {
        return get_native_status(state, instance_path).await;
    }

    let existing = get_native_status(state, instance_path).await?;
    if existing.state == "up_to_date" {
        return Ok(existing);
    }

    let dummy_bar;
    let bar = if let Some(b) = loading_bar {
        b
    } else {
        dummy_bar = init_loading(
            LoadingBarType::MinecraftDownload {
                instance_name: instance.name.clone(),
                instance_id: instance.id.clone(),
            },
            100.0,
            "Сборка нативных модов Horizon...",
        )
        .await?;
        &dummy_bar
    };

    let caches_dir = state.directories.caches_dir();
    let compiler_exe = ensure_compiler_exe(&caches_dir, Some(bar)).await?;
    ensure_sdk_base_staged(state, instance, Some(bar)).await?;

    let _ = emit_loading(bar, 65.0, Some("Распаковка исходников нативных модов..."));
    let staged_sources = stage_native_sources(&instance_dir, &enabled_native)?;

    let home = compiler_home(&caches_dir);
    let _ = emit_loading(
        bar,
        75.0,
        Some("Компиляция нативных модов Horizon (это может занять 1–3 минуты)..."),
    );

    let mut cmd = Command::new(&compiler_exe);
    cmd.arg("native-build")
        .arg("--instance")
        .arg("horizon")
        .arg("--trust-native-code")
        .arg("--version")
        .arg(OFFLINE_BASE_TAG)
        .arg(staged_sources.path())
        .env("HORIZON_HOME", &instance_dir)
        .env("HORIZON_LAUNCHER_HOME", &home)
        .env("HORIZON_SDK_BASE", SDK_MIRROR)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "Never")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    let mut child = cmd.spawn().map_err(|e| {
        crate::ErrorKind::LauncherError(format!(
            "Не удалось запустить компилятор horizon-launcher.exe: {e}"
        ))
    })?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let instance_id_log = instance.id.clone();

    let out_task = tokio::spawn(async move {
        if let Some(s) = stdout {
            let mut lines = BufReader::new(s).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let t = line.trim();
                if !t.is_empty() {
                    crate::state::emit_legacy_log_pub(&instance_id_log, &format!("[Horizon Native] {t}"));
                }
            }
        }
    });

    let err_task = tokio::spawn(async move {
        let mut collected = Vec::new();
        if let Some(s) = stderr {
            let mut lines = BufReader::new(s).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let t = line.trim().to_string();
                if !t.is_empty() {
                    collected.push(t);
                    if collected.len() > 30 {
                        collected.remove(0);
                    }
                }
            }
        }
        collected
    });

    let status = child.wait().await?;
    let _ = out_task.await;
    let err_lines = err_task.await.unwrap_or_default();
    drop(staged_sources);

    if !status.success() {
        let tail = err_lines
            .into_iter()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(crate::ErrorKind::LauncherError(format!(
            "Ошибка компиляции нативных модов Horizon (код {:?}):\n{}",
            status.code(),
            tail
        ))
        .into());
    }

    let _ = emit_loading(bar, 100.0, Some("Нативные моды собраны!"));
    let final_status = get_native_status(state, instance_path).await?;
    if final_status.state != "up_to_date" {
        return Err(crate::ErrorKind::LauncherError(
            "Сборка завершилась, но подходящий бинарник native-* не найден".to_string(),
        )
        .into());
    }

    Ok(final_status)
}

pub async fn get_native_status_by_path(instance_path: &str) -> Result<HorizonNativeStatus> {
    let state = State::get().await?;
    get_native_status(&state, instance_path).await
}

pub async fn build_native_client_by_path(
    instance_id: &str,
    instance_path: &str,
) -> Result<HorizonNativeStatus> {
    let state = State::get().await?;
    let ctx =
        crate::state::instances::adapters::sqlite::instance_rows::get_instance_launch_context(
            instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            crate::ErrorKind::LauncherError(format!("Инстанс Horizon не найден: {instance_id}"))
        })?;
    build_native_client(&state, &ctx.instance, instance_path, None).await
}
