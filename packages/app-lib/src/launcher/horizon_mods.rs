use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use tokio::fs;

const HORIZON_MOD_INDEX_JSON: &str = include_str!("horizon_mod_index.json");
const MIRROR_FILE_ROOT: &str = "https://horizonmc.info/files/";
const ICON_RAW_BASE: &str =
    "https://raw.githubusercontent.com/eltanschauung/horizon-mods/main/icons/";

#[derive(Debug, Deserialize)]
struct RawHorizonIndex {
    #[serde(default)]
    projects: Vec<RawHorizonProject>,
    #[serde(default)]
    revoked: Vec<RawRevokedEntry>,
}

#[derive(Debug, Deserialize, Clone)]
struct RawHorizonProject {
    id: String,
    kind: String,
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    versions: Vec<RawHorizonVersion>,
}

#[derive(Debug, Deserialize, Clone)]
struct RawHorizonVersion {
    version: String,
    #[serde(default)]
    game: Option<String>,
    #[serde(default)]
    file: Option<RawHorizonFile>,
}

#[derive(Debug, Deserialize, Clone)]
struct RawHorizonFile {
    #[serde(default)]
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    sha256: String,
}

#[derive(Debug, Deserialize)]
struct RawRevokedEntry {
    id: String,
    #[serde(default)]
    sha256: Option<String>,
}

static PARSED_INDEX: LazyLock<RawHorizonIndex> = LazyLock::new(|| {
    serde_json::from_str::<RawHorizonIndex>(HORIZON_MOD_INDEX_JSON).unwrap_or(RawHorizonIndex {
        projects: Vec::new(),
        revoked: Vec::new(),
    })
});

#[derive(Debug, Serialize)]
pub struct HorizonModSearchItem {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    pub categories: Vec<String>,
    pub icon_url: String,
    pub latest_version: String,
    pub file_name: String,
    pub file_size: u64,
}

#[derive(Debug, Serialize)]
pub struct HorizonModSearchResponse {
    pub hits: Vec<HorizonModSearchItem>,
    pub total_hits: usize,
    pub offset: usize,
    pub limit: usize,
}

#[derive(Debug, Serialize)]
pub struct HorizonInstalledMod {
    pub id: String,
    pub name: String,
    pub file_name: String,
    pub enabled: bool,
    pub size: u64,
}

fn is_revoked(id: &str, sha256: &str) -> bool {
    PARSED_INDEX.revoked.iter().any(|r| {
        r.id == id
            && r.sha256
                .as_deref()
                .map(|s| s.eq_ignore_ascii_case(sha256))
                .unwrap_or(true)
    })
}

fn resolve_best_version<'a>(proj: &'a RawHorizonProject) -> Option<&'a RawHorizonVersion> {
    proj.versions
        .iter()
        .find(|v| v.game.as_deref() == Some("26.3") || v.game.is_none())
        .or_else(|| proj.versions.first())
}

#[derive(Debug, Serialize)]
pub struct HorizonModVersionInfo {
    pub version: String,
    pub game: String,
    pub file_name: String,
    pub file_size: u64,
}

#[derive(Debug, Serialize)]
pub struct HorizonModDetails {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub description: String,
    pub authors: Vec<String>,
    pub downloads: u64,
    pub categories: Vec<String>,
    pub icon_url: String,
    pub source: Option<String>,
    pub versions: Vec<HorizonModVersionInfo>,
}

pub fn get_mod_details(project_id: &str) -> Result<HorizonModDetails> {
    let p = PARSED_INDEX
        .projects
        .iter()
        .find(|p| p.id == project_id && p.kind == "mod")
        .ok_or_else(|| {
            crate::ErrorKind::LauncherError(format!("Мод '{project_id}' не найден в каталоге Horizon"))
        })?;

    let versions = p
        .versions
        .iter()
        .filter_map(|v| {
            let file = v.file.as_ref()?;
            if file.sha256.is_empty() || is_revoked(&p.id, &file.sha256) {
                return None;
            }
            Some(HorizonModVersionInfo {
                version: v.version.clone(),
                game: v.game.clone().unwrap_or_else(|| "26.3".to_string()),
                file_name: file.name.clone(),
                file_size: file.size,
            })
        })
        .collect();

    Ok(HorizonModDetails {
        project_id: p.id.clone(),
        slug: p.id.clone(),
        title: p.name.clone(),
        summary: p.summary.clone(),
        description: if p.description.is_empty() {
            p.summary.clone()
        } else {
            p.description.clone()
        },
        authors: p.authors.clone(),
        downloads: p.downloads,
        categories: p.categories.clone(),
        icon_url: format!("{}{}.png", ICON_RAW_BASE, p.id),
        source: None,
        versions,
    })
}

pub fn search_mods(
    query: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    sort: Option<String>,
) -> HorizonModSearchResponse {
    let q = query.unwrap_or_default().trim().to_lowercase();
    let off = offset.unwrap_or(0);
    let lim = limit.unwrap_or(20).clamp(1, 100);
    let sort_key = sort.unwrap_or_else(|| "downloads".to_string());

    let mut filtered: Vec<&RawHorizonProject> = PARSED_INDEX
        .projects
        .iter()
        .filter(|p| p.kind == "mod")
        .filter(|p| {
            let Some(ver) = resolve_best_version(p) else {
                return false;
            };
            let Some(file) = ver.file.as_ref() else {
                return false;
            };
            if file.sha256.is_empty() || is_revoked(&p.id, &file.sha256) {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            p.name.to_lowercase().contains(&q)
                || p.id.to_lowercase().contains(&q)
                || p.summary.to_lowercase().contains(&q)
                || p.authors.iter().any(|a| a.to_lowercase().contains(&q))
        })
        .collect();

    match sort_key.as_str() {
        "newest" | "updated" => filtered.reverse(),
        "name" => filtered.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        _ => filtered.sort_by(|a, b| b.downloads.cmp(&a.downloads)),
    }

    let total_hits = filtered.len();
    let hits = filtered
        .into_iter()
        .skip(off)
        .take(lim)
        .filter_map(|p| {
            let ver = resolve_best_version(p)?;
            let file = ver.file.as_ref()?;
            let author = p
                .authors
                .first()
                .cloned()
                .unwrap_or_else(|| "Horizon Community".to_string());
            Some(HorizonModSearchItem {
                project_id: p.id.clone(),
                slug: p.id.clone(),
                title: p.name.clone(),
                description: if p.summary.is_empty() {
                    p.description.chars().take(180).collect()
                } else {
                    p.summary.clone()
                },
                author,
                downloads: p.downloads,
                categories: p.categories.clone(),
                icon_url: format!("{}{}.png", ICON_RAW_BASE, p.id),
                latest_version: ver.version.clone(),
                file_name: file.name.clone(),
                file_size: file.size,
            })
        })
        .collect();

    HorizonModSearchResponse {
        hits,
        total_hits,
        offset: off,
        limit: lim,
    }
}

fn read_mods_txt(path: &Path) -> HashMap<String, bool> {
    let mut map = HashMap::new();
    let Ok(content) = std::fs::read_to_string(path) else {
        return map;
    };
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("mod.") {
            if let Some((id, val)) = rest.split_once(':') {
                map.insert(id.trim().to_string(), val.trim() != "false");
            }
        }
    }
    map
}

fn write_mods_txt_entry(path: &Path, mod_id: &str, enabled: bool) -> std::io::Result<()> {
    let existing = std::fs::read_to_string(path).unwrap_or_default();
    let key = format!("mod.{mod_id}:");
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|l| !l.trim_start().starts_with(&key))
        .map(|l| l.to_string())
        .collect();
    lines.push(format!("mod.{mod_id}:{}", if enabled { "true" } else { "false" }));
    std::fs::write(path, lines.join("\n") + "\n")
}

async fn resolve_instance_dir(instance_id_or_path: &str) -> Result<PathBuf> {
    let candidate = PathBuf::from(instance_id_or_path);
    if candidate.is_absolute() && candidate.exists() {
        return Ok(candidate);
    }
    crate::api::instance::get_full_path_by_path(instance_id_or_path).await
}

pub async fn list_installed_mods(instance_path: &str) -> Result<Vec<HorizonInstalledMod>> {
    let dir = resolve_instance_dir(instance_path).await?;
    let mods_dir = dir.join("horizon-mods");
    let switches = read_mods_txt(&dir.join("horizon-mods.txt"));

    if !mods_dir.exists() {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    let mut entries = fs::read_dir(&mods_dir).await?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()) else {
            continue;
        };
        if !file_name.ends_with(".hmod") {
            continue;
        }
        let id = file_name.trim_end_matches(".hmod").to_string();
        let display_name = PARSED_INDEX
            .projects
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| id.clone());
        let size = entry.metadata().await.map(|m| m.len()).unwrap_or(0);
        let enabled = *switches.get(&id).unwrap_or(&true);
        out.push(HorizonInstalledMod {
            id,
            name: display_name,
            file_name,
            enabled,
            size,
        });
    }

    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

pub async fn install_mod(
    instance_path: &str,
    project_id: &str,
    version: Option<String>,
) -> Result<HorizonInstalledMod> {
    let project = PARSED_INDEX
        .projects
        .iter()
        .find(|p| p.id == project_id && p.kind == "mod")
        .ok_or_else(|| {
            crate::ErrorKind::LauncherError(format!("Мод '{project_id}' не найден в каталоге Horizon"))
        })?;

    let ver = match version.as_deref() {
        Some(v) if !v.is_empty() => project
            .versions
            .iter()
            .find(|item| item.version == v)
            .or_else(|| resolve_best_version(project)),
        _ => resolve_best_version(project),
    }
    .ok_or_else(|| {
        crate::ErrorKind::LauncherError(format!("Нет подходящей версии для мода {}", project.name))
    })?;

    let file = ver.file.as_ref().ok_or_else(|| {
        crate::ErrorKind::LauncherError(format!("У мода {} отсутствует файл", project.name))
    })?;

    let url = format!("{}{}/{}/", MIRROR_FILE_ROOT, project.id, ver.version);
    let client = reqwest::Client::builder()
        .user_agent("bedringh-launcher/1.0")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .unwrap_or_default();

    let resp = client.get(&url).send().await?;
    if !resp.status().is_success() {
        return Err(crate::ErrorKind::LauncherError(format!(
            "Зеркало Horizon временно недоступно для {} ({}): HTTP {}",
            project.name,
            ver.version,
            resp.status()
        ))
        .into());
    }

    let bytes = resp.bytes().await?;
    if !file.sha256.is_empty() {
        let actual_hex = format!("{:x}", Sha256::digest(&bytes));
        if !actual_hex.eq_ignore_ascii_case(&file.sha256) {
            return Err(crate::ErrorKind::LauncherError(format!(
                "Контрольная сумма SHA-256 не совпала для {}",
                project.name
            ))
            .into());
        }
    }

    let dir = resolve_instance_dir(instance_path).await?;
    let mods_dir = dir.join("horizon-mods");
    fs::create_dir_all(&mods_dir).await?;

    let file_name = format!("{}.hmod", project.id);
    let dest = mods_dir.join(&file_name);
    fs::write(&dest, &bytes).await?;
    let _ = write_mods_txt_entry(&dir.join("horizon-mods.txt"), &project.id, true);

    Ok(HorizonInstalledMod {
        id: project.id.clone(),
        name: project.name.clone(),
        file_name,
        enabled: true,
        size: bytes.len() as u64,
    })
}

pub async fn toggle_mod(instance_path: &str, mod_id: &str, enabled: bool) -> Result<()> {
    let dir = resolve_instance_dir(instance_path).await?;
    write_mods_txt_entry(&dir.join("horizon-mods.txt"), mod_id, enabled)?;
    Ok(())
}

pub async fn delete_mod(instance_path: &str, mod_id: &str) -> Result<()> {
    let dir = resolve_instance_dir(instance_path).await?;
    let mod_file = dir.join("horizon-mods").join(format!("{mod_id}.hmod"));
    if mod_file.exists() {
        fs::remove_file(&mod_file).await?;
    }
    let txt_path = dir.join("horizon-mods.txt");
    if let Ok(existing) = std::fs::read_to_string(&txt_path) {
        let key = format!("mod.{mod_id}:");
        let lines: Vec<&str> = existing
            .lines()
            .filter(|l| !l.trim_start().starts_with(&key))
            .collect();
        let _ = std::fs::write(&txt_path, lines.join("\n") + "\n");
    }
    Ok(())
}
