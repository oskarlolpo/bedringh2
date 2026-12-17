use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use tokio::fs;
use tokio::sync::OnceCell;

const HORIZON_MOD_INDEX_JSON: &str = include_str!("horizon_mod_index.json");
const MIRROR_FILE_ROOT: &str = "https://horizonmc.info/files/";
const REMOTE_INDEX_URL: &str = "https://dl.playhorizon.dev/mods/index.json";
const REMOTE_ICON_BASE: &str = "https://dl.playhorizon.dev/mods/pages/icons/";
const REMOTE_RELEASE_BASE: &str = "https://dl.playhorizon.dev/mods/releases/";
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
    tags: Vec<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    published: Option<String>,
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

#[derive(Debug, Deserialize)]
struct RemoteHorizonIndex {
    #[serde(default)]
    mods: Vec<RemoteHorizonMod>,
    #[serde(default)]
    skipped_revoked: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RemoteHorizonMod {
    id: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    version: String,
    #[serde(default)]
    published: Option<String>,
    #[serde(default)]
    game: Option<String>,
    #[serde(default)]
    file: String,
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    downloads: Option<u64>,
}

#[derive(Debug, Clone)]
struct MergedHorizonProject {
    id: String,
    kind: String,
    name: String,
    summary: String,
    description: String,
    authors: Vec<String>,
    downloads: u64,
    categories: Vec<String>,
    tags: Vec<String>,
    source: Option<String>,
    license: Option<String>,
    published: Option<String>,
    icon_url: String,
    versions: Vec<RawHorizonVersion>,
}

static PARSED_INDEX: LazyLock<RawHorizonIndex> = LazyLock::new(|| {
    serde_json::from_str::<RawHorizonIndex>(HORIZON_MOD_INDEX_JSON).unwrap_or(RawHorizonIndex {
        projects: Vec::new(),
        revoked: Vec::new(),
    })
});

static MERGED_INDEX: OnceCell<Vec<MergedHorizonProject>> = OnceCell::const_new();

fn build_base_projects() -> Vec<MergedHorizonProject> {
    PARSED_INDEX
        .projects
        .iter()
        .map(|p| MergedHorizonProject {
            id: p.id.clone(),
            kind: p.kind.clone(),
            name: p.name.clone(),
            summary: p.summary.clone(),
            description: p.description.clone(),
            authors: p.authors.clone(),
            downloads: p.downloads,
            categories: p.categories.clone(),
            tags: p.tags.clone(),
            source: p.source.clone(),
            license: p.license.clone(),
            published: p.published.clone(),
            icon_url: format!("{}{}.png", REMOTE_ICON_BASE, p.id),
            versions: p.versions.clone(),
        })
        .collect()
}

async fn get_merged_projects() -> &'static Vec<MergedHorizonProject> {
    MERGED_INDEX
        .get_or_init(|| async {
            let mut projects = build_base_projects();
            let mut by_id: HashMap<String, usize> = projects
                .iter()
                .enumerate()
                .map(|(i, p)| (p.id.clone(), i))
                .collect();

            let client = reqwest::Client::builder()
                .user_agent("bedringh-launcher/1.0")
                .timeout(std::time::Duration::from_secs(6))
                .build()
                .unwrap_or_default();

            if let Ok(resp) = client.get(REMOTE_INDEX_URL).send().await {
                if resp.status().is_success() {
                    if let Ok(remote) = resp.json::<RemoteHorizonIndex>().await {
                        let revoked_set: std::collections::HashSet<String> =
                            remote.skipped_revoked.into_iter().collect();
                        projects.retain(|p| !revoked_set.contains(&p.id));
                        by_id = projects
                            .iter()
                            .enumerate()
                            .map(|(i, p)| (p.id.clone(), i))
                            .collect();

                        for rm in remote.mods {
                            if revoked_set.contains(&rm.id) {
                                continue;
                            }
                            let remote_ver = if !rm.version.is_empty() && !rm.sha256.is_empty() {
                                Some(RawHorizonVersion {
                                    version: rm.version.clone(),
                                    game: rm.game.clone().or_else(|| Some("26.3".to_string())),
                                    file: Some(RawHorizonFile {
                                        name: if rm.file.is_empty() {
                                            format!("{}-{}.hmod", rm.id, rm.version)
                                        } else {
                                            rm.file.clone()
                                        },
                                        size: rm.size,
                                        sha256: rm.sha256.clone(),
                                    }),
                                })
                            } else {
                                None
                            };

                            if let Some(&idx) = by_id.get(&rm.id) {
                                let p = &mut projects[idx];
                                if !rm.name.is_empty() {
                                    p.name = rm.name;
                                }
                                if !rm.summary.is_empty() {
                                    p.summary = rm.summary;
                                }
                                if !rm.authors.is_empty() {
                                    p.authors = rm.authors;
                                }
                                if !rm.categories.is_empty() {
                                    p.categories = rm.categories;
                                }
                                if !rm.tags.is_empty() {
                                    p.tags = rm.tags;
                                }
                                if rm.license.is_some() {
                                    p.license = rm.license;
                                }
                                if rm.published.is_some() {
                                    p.published = rm.published;
                                }
                                if let Some(dl) = rm.downloads {
                                    if dl > p.downloads {
                                        p.downloads = dl;
                                    }
                                }
                                if let Some(rv) = remote_ver {
                                    if !p.versions.iter().any(|v| v.version == rv.version) {
                                        p.versions.insert(0, rv);
                                    }
                                }
                            } else {
                                let new_idx = projects.len();
                                by_id.insert(rm.id.clone(), new_idx);
                                projects.push(MergedHorizonProject {
                                    icon_url: format!("{}{}.png", REMOTE_ICON_BASE, rm.id),
                                    id: rm.id,
                                    kind: rm.kind,
                                    name: rm.name,
                                    summary: rm.summary.clone(),
                                    description: rm.summary,
                                    authors: rm.authors,
                                    downloads: rm.downloads.unwrap_or(0),
                                    categories: rm.categories,
                                    tags: rm.tags,
                                    source: None,
                                    license: rm.license,
                                    published: rm.published,
                                    versions: remote_ver.into_iter().collect(),
                                });
                            }
                        }
                    }
                }
            }

            // Fallback icon url if remote isn't used
            for p in &mut projects {
                if p.icon_url.is_empty() {
                    p.icon_url = format!("{}{}.png", ICON_RAW_BASE, p.id);
                }
            }

            projects
        })
        .await
}

#[derive(Debug, Serialize)]
pub struct HorizonModSearchItem {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub authors: Vec<String>,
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
    pub author: String,
    pub version: String,
    pub icon_url: String,
    pub folder: String,
    pub file_name: String,
    pub enabled: boolean_alias::BoolType,
    pub has_native_code: bool,
    pub size: u64,
}

mod boolean_alias {
    pub type BoolType = bool;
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

fn resolve_best_version<'a>(proj: &'a MergedHorizonProject) -> Option<&'a RawHorizonVersion> {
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
    pub sha256: String,
    pub download_url: String,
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
    pub tags: Vec<String>,
    pub icon_url: String,
    pub source: Option<String>,
    pub issues_url: Option<String>,
    pub website_url: String,
    pub license: Option<String>,
    pub published: Option<String>,
    pub versions: Vec<HorizonModVersionInfo>,
}

fn derive_issues_url(id: &str, source: Option<&str>) -> Option<String> {
    if let Some(src) = source {
        let trimmed = src.trim().trim_end_matches('/');
        if trimmed.starts_with("https://github.com/") || trimmed.starts_with("https://gitlab.com/") {
            return Some(format!("{trimmed}/issues"));
        }
    }
    Some(format!(
        "https://gitlab.com/horizon-rust/horizon-mods/-/issues/new?issue%5Btitle%5D={id}"
    ))
}

fn is_mod_kind(kind: &str) -> bool {
    kind == "mod" || kind == "native-mod"
}

pub async fn get_mod_details(project_id: &str) -> Result<HorizonModDetails> {
    let projects = get_merged_projects().await;
    let p = projects
        .iter()
        .find(|p| p.id == project_id && is_mod_kind(&p.kind))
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
            let file_name = if file.name.is_empty() {
                format!("{}-{}.hmod", p.id, v.version)
            } else {
                file.name.clone()
            };
            Some(HorizonModVersionInfo {
                version: v.version.clone(),
                game: v.game.clone().unwrap_or_else(|| "26.3".to_string()),
                download_url: format!("{}{}-{}/{}", REMOTE_RELEASE_BASE, p.id, v.version, file_name),
                file_name,
                file_size: file.size,
                sha256: file.sha256.clone(),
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
        tags: p.tags.clone(),
        icon_url: p.icon_url.clone(),
        issues_url: derive_issues_url(&p.id, p.source.as_deref()),
        source: p.source.clone(),
        website_url: format!("https://playhorizon.dev/mods/{}", p.id),
        license: p.license.clone(),
        published: p.published.clone(),
        versions,
    })
}

pub async fn search_mods(
    query: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    sort: Option<String>,
    categories: Option<Vec<String>>,
) -> HorizonModSearchResponse {
    let projects = get_merged_projects().await;
    let q = query.unwrap_or_default().trim().to_lowercase();
    let off = offset.unwrap_or(0);
    let lim = limit.unwrap_or(20).clamp(1, 100);
    let sort_key = sort.unwrap_or_else(|| "downloads".to_string());
    let wanted_cats: Vec<String> = categories
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.trim().to_lowercase())
        .filter(|c| !c.is_empty())
        .collect();

    let mut filtered: Vec<&MergedHorizonProject> = projects
        .iter()
        .filter(|p| is_mod_kind(&p.kind))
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
            if !wanted_cats.is_empty() {
                let has_cat = wanted_cats.iter().any(|wc| {
                    p.categories
                        .iter()
                        .any(|pc| pc.eq_ignore_ascii_case(wc))
                });
                if !has_cat {
                    return false;
                }
            }
            if q.is_empty() {
                return true;
            }
            p.name.to_lowercase().contains(&q)
                || p.id.to_lowercase().contains(&q)
                || p.summary.to_lowercase().contains(&q)
                || p.authors.iter().any(|a| a.to_lowercase().contains(&q))
                || p.tags.iter().any(|t| t.to_lowercase().contains(&q))
        })
        .collect();

    match sort_key.as_str() {
        "newest" | "updated" => filtered.sort_by(|a, b| b.published.cmp(&a.published)),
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
            let author = if p.authors.is_empty() {
                "Horizon Community".to_string()
            } else {
                p.authors.join(", ")
            };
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
                authors: p.authors.clone(),
                downloads: p.downloads,
                categories: p.categories.clone(),
                icon_url: p.icon_url.clone(),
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

pub async fn resolve_instance_dir(instance_id_or_path: &str) -> Result<PathBuf> {
    let candidate = PathBuf::from(instance_id_or_path);
    if candidate.is_absolute() && candidate.exists() {
        return Ok(candidate);
    }
    crate::api::instance::get_full_path_by_path(instance_id_or_path).await
}

fn detect_native_code_bytes(bytes: &[u8]) -> bool {
    use std::io::{Cursor, Read};
    let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(bytes)) else {
        return false;
    };
    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else {
            continue;
        };
        if entry.name() == "horizon-mod.toml" {
            let mut text = String::new();
            if entry.read_to_string(&mut text).is_ok() {
                return text.lines().any(|l| {
                    let t = l.trim();
                    t == "[native]" || t.starts_with("[native.")
                });
            }
            return false;
        }
    }
    false
}

fn detect_wasm_mod_bytes(bytes: &[u8]) -> bool {
    use std::io::{Cursor, Read};
    let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(bytes)) else {
        return false;
    };
    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else {
            continue;
        };
        if entry.name() == "mod.wasm" {
            return true;
        }
        if entry.name() == "horizon-mod.toml" {
            let mut text = String::new();
            if entry.read_to_string(&mut text).is_ok()
                && text.lines().any(|l| {
                    let t = l.trim();
                    t == "[wasm]" || t.starts_with("[wasm.")
                })
            {
                return true;
            }
        }
    }
    false
}

fn detect_native_code_file(path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    detect_native_code_bytes(&bytes)
}

pub async fn list_installed_mods(instance_path: &str) -> Result<Vec<HorizonInstalledMod>> {
    let dir = resolve_instance_dir(instance_path).await?;
    let switches = read_mods_txt(&dir.join("horizon-mods.txt"));
    let projects = get_merged_projects().await;

    let mut out = Vec::new();
    for folder_name in ["horizon-native-mods", "horizon-mods"] {
        let mods_dir = dir.join(folder_name);
        if !mods_dir.exists() {
            continue;
        }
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
            let proj = projects.iter().find(|p| p.id == id);
            let display_name = proj
                .map(|p| p.name.clone())
                .unwrap_or_else(|| id.clone());
            let author = proj
                .and_then(|p| {
                    if p.authors.is_empty() {
                        None
                    } else {
                        Some(p.authors.join(", "))
                    }
                })
                .unwrap_or_else(|| "Horizon".to_string());
            let version = proj
                .and_then(|p| resolve_best_version(p).map(|v| v.version.clone()))
                .unwrap_or_else(|| "26.3".to_string());
            let icon_url = proj
                .map(|p| p.icon_url.clone())
                .unwrap_or_else(|| format!("{}{}.png", REMOTE_ICON_BASE, id));
            let size = entry.metadata().await.map(|m| m.len()).unwrap_or(0);
            let enabled = *switches.get(&id).unwrap_or(&true);
            let has_native_code = detect_native_code_file(&path);
            out.push(HorizonInstalledMod {
                id,
                name: display_name,
                author,
                version,
                icon_url,
                folder: folder_name.to_string(),
                file_name,
                enabled,
                has_native_code,
                size,
            });
        }
    }

    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

pub async fn install_mod(
    instance_path: &str,
    project_id: &str,
    version: Option<String>,
) -> Result<HorizonInstalledMod> {
    let projects = get_merged_projects().await;
    let project = projects
        .iter()
        .find(|p| p.id == project_id && is_mod_kind(&p.kind))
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

    let remote_file_name = if file.name.is_empty() {
        format!("{}-{}.hmod", project.id, ver.version)
    } else {
        file.name.clone()
    };
    let urls = [
        format!("{}{}-{}/{}", REMOTE_RELEASE_BASE, project.id, ver.version, remote_file_name),
        format!("{}{}/{}/", MIRROR_FILE_ROOT, project.id, ver.version),
    ];

    let client = reqwest::Client::builder()
        .user_agent("bedringh-launcher/1.0")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .unwrap_or_default();

    let mut downloaded_bytes: Option<Vec<u8>> = None;
    let mut last_err = String::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(b) => {
                    downloaded_bytes = Some(b.to_vec());
                    break;
                }
                Err(e) => last_err = e.to_string(),
            },
            Ok(resp) => last_err = format!("HTTP {}", resp.status()),
            Err(e) => last_err = e.to_string(),
        }
    }

    let bytes = downloaded_bytes.ok_or_else(|| {
        crate::ErrorKind::LauncherError(format!(
            "Зеркало Horizon временно недоступно для {} ({}): {}",
            project.name, ver.version, last_err
        ))
    })?;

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

    let has_native_code = detect_native_code_bytes(&bytes);
    let is_wasm_mod = detect_wasm_mod_bytes(&bytes);
    let final_bytes = if has_native_code || is_wasm_mod {
        bytes
    } else {
        sanitize_hmod_manifest(&bytes).unwrap_or(bytes)
    };

    let dir = resolve_instance_dir(instance_path).await?;
    let folder_name = "horizon-mods";
    let mods_dir = dir.join(folder_name);
    fs::create_dir_all(&mods_dir).await?;

    let file_name = format!("{}.hmod", project.id);
    let dest = mods_dir.join(&file_name);
    fs::write(&dest, &final_bytes).await?;
    let _ = write_mods_txt_entry(&dir.join("horizon-mods.txt"), &project.id, true);

    let author = if project.authors.is_empty() {
        "Horizon".to_string()
    } else {
        project.authors.join(", ")
    };

    Ok(HorizonInstalledMod {
        id: project.id.clone(),
        name: project.name.clone(),
        author,
        version: ver.version.clone(),
        icon_url: project.icon_url.clone(),
        folder: folder_name.to_string(),
        file_name,
        enabled: true,
        has_native_code,
        size: final_bytes.len() as u64,
    })
}

fn filter_horizon_mod_toml(raw: &str) -> String {
    const ALLOWED_KEYS: &[&str] = &[
        "id",
        "name",
        "version",
        "description",
        "authors",
        "api",
        "side",
        "capabilities",
        "namespaces",
        "experimental",
    ];
    let mut out = Vec::new();
    let mut skip_section = false;
    let mut skip_multiline_array = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if skip_multiline_array {
            if trimmed.contains(']') {
                skip_multiline_array = false;
            }
            continue;
        }
        if trimmed.starts_with('[') {
            let sec_name = trimmed
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim()
                .split('.')
                .next()
                .unwrap_or("");
            skip_section = !ALLOWED_KEYS.contains(&sec_name);
            if !skip_section {
                out.push(line);
            }
            continue;
        }
        if skip_section {
            continue;
        }
        if !trimmed.is_empty() && !trimmed.starts_with('#') {
            if let Some((key, val)) = trimmed.split_once('=') {
                let k = key.trim();
                if !ALLOWED_KEYS.contains(&k) {
                    if val.trim_start().starts_with('[') && !val.contains(']') {
                        skip_multiline_array = true;
                    }
                    continue;
                }
            }
        }
        out.push(line);
    }

    out.join("\n") + "\n"
}

fn sanitize_hmod_manifest(bytes: &[u8]) -> Option<Vec<u8>> {
    use std::io::{Cursor, Read, Write};
    let reader = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(reader).ok()?;
    let has_manifest = (0..archive.len()).any(|i| {
        archive
            .by_index(i)
            .map(|f| f.name() == "horizon-mod.toml")
            .unwrap_or(false)
    });
    if !has_manifest {
        return None;
    }

    let mut out_buf = Cursor::new(Vec::with_capacity(bytes.len()));
    {
        let mut writer = zip::ZipWriter::new(&mut out_buf);
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).ok()?;
            let name = entry.name().to_string();
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(entry.compression());

            if entry.is_dir() {
                writer.add_directory(&name, options).ok()?;
                continue;
            }

            let mut data = Vec::new();
            entry.read_to_end(&mut data).ok()?;

            writer.start_file(&name, options).ok()?;
            if name == "horizon-mod.toml" {
                if let Ok(text) = std::str::from_utf8(&data) {
                    let filtered = filter_horizon_mod_toml(text);
                    writer.write_all(filtered.as_bytes()).ok()?;
                    continue;
                }
            }
            writer.write_all(&data).ok()?;
        }
        writer.finish().ok()?;
    }
    Some(out_buf.into_inner())
}

pub async fn toggle_mod(instance_path: &str, mod_id: &str, enabled: bool) -> Result<()> {
    let dir = resolve_instance_dir(instance_path).await?;
    write_mods_txt_entry(&dir.join("horizon-mods.txt"), mod_id, enabled)?;
    Ok(())
}

pub async fn delete_mod(instance_path: &str, mod_id: &str) -> Result<()> {
    let dir = resolve_instance_dir(instance_path).await?;
    for folder_name in ["horizon-native-mods", "horizon-mods"] {
        let mod_file = dir.join(folder_name).join(format!("{mod_id}.hmod"));
        if mod_file.exists() {
            fs::remove_file(&mod_file).await?;
        }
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
