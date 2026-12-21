//! Logic for launching Minecraft
use crate::data::ModLoader;
use crate::event::emit::{emit_instance, emit_loading, init_loading};
use crate::event::{InstancePayloadType, LoadingBarType};
use crate::install::{
    InstallJavaStep, InstallPhaseDetails, InstallPhaseId, InstallProgress,
    InstallProgressReporter,
};
use crate::instance::QuickPlayType;
use crate::launcher::download::download_log_config;
use crate::launcher::io::IOError;
use crate::launcher::quick_play_version::{
    QuickPlayServerVersion, QuickPlayVersion,
};
use crate::server_address::{ServerAddress, parse_server_address};
use crate::state::server_join_log::JoinLogEntry;
use crate::state::{
    Credentials, InstanceInstallStage, InstanceLaunchContext, InstanceLink,
    JavaVersion, MemorySettings, ProcessMetadata, SandboxSettings, WindowSize,
};
use crate::util::io;
use crate::util::rpc::RpcServerBuilder;
use crate::{State, get_resource_file, process};
use chrono::Utc;
use daedalus as d;
use daedalus::minecraft::{LoggingSide, RuleAction, VersionInfo};
use daedalus::modded::{LoaderVersion, Manifest};
use regex::Regex;
use serde::Deserialize;
use std::fmt::Write;
use std::path::PathBuf;
use tokio::process::Command;

mod args;
mod sandbox;

pub mod bedrock;
pub mod horizon;
pub mod horizon_mods;
pub mod horizon_native;
pub mod download;
pub mod hooks;
pub mod inject;
pub mod job;
pub mod klauncher;
pub mod tlauncher;
pub mod bedringh;
pub mod elyby;
pub mod external_auth_libraries;
pub mod pe;
pub mod quick_play_version;

// All nones -> disallowed
// 1+ true -> allowed
// 1+ false -> disallowed
#[tracing::instrument]
pub fn parse_rules(
    rules: &[d::minecraft::Rule],
    java_version: &str,
    quick_play_type: &QuickPlayType,
    minecraft_updated: bool,
) -> bool {
    let mut x = rules
        .iter()
        .map(|x| {
            parse_rule(x, java_version, quick_play_type, minecraft_updated)
        })
        .collect::<Vec<Option<bool>>>();

    if rules
        .iter()
        .all(|x| matches!(x.action, RuleAction::Disallow))
    {
        x.push(Some(true))
    }

    !(x.iter().any(|x| x == &Some(false)) || x.iter().all(|x| x.is_none()))
}

// if anything is disallowed, it should NOT be included
// if anything is not disallowed, it shouldn't factor in final result
// if anything is not allowed, it should NOT be included
// if anything is allowed, it should be included
#[tracing::instrument]
pub fn parse_rule(
    rule: &d::minecraft::Rule,
    java_version: &str,
    quick_play_type: &QuickPlayType,
    minecraft_updated: bool,
) -> Option<bool> {
    use d::minecraft::{Rule, RuleAction};

    let res = match rule {
        Rule { os: Some(os), .. } => {
            crate::util::platform::os_rule(os, java_version, minecraft_updated)
        }
        Rule {
            features: Some(features),
            ..
        } => {
            !features.is_demo_user.unwrap_or(true)
                || features.has_custom_resolution.unwrap_or(false)
                || !features.has_quick_plays_support.unwrap_or(true)
                || (features.is_quick_play_singleplayer.unwrap_or(false)
                    && matches!(
                        quick_play_type,
                        QuickPlayType::Singleplayer(_)
                    ))
                || (features.is_quick_play_multiplayer.unwrap_or(false)
                    && matches!(quick_play_type, QuickPlayType::Server(..)))
                || !features.is_quick_play_realms.unwrap_or(true)
        }
        _ => return Some(true),
    };

    match rule.action {
        RuleAction::Allow => {
            if res {
                Some(true)
            } else {
                Some(false)
            }
        }
        RuleAction::Disallow => {
            if res {
                Some(false)
            } else {
                None
            }
        }
    }
}

macro_rules! processor_rules {
    ($dest:expr; $($name:literal : client => $client:expr, server => $server:expr;)+) => {
        $(std::collections::HashMap::insert(
            $dest,
            String::from($name),
            daedalus::modded::SidedDataEntry {
                client: String::from($client),
                server: String::from($server),
            },
        );)+
    }
}

pub async fn get_java_version_from_launch_context(
    context: &InstanceLaunchContext,
    version_info: &VersionInfo,
) -> crate::Result<Option<JavaVersion>> {
    if let Some(java) = context.launch_overrides.java_path.as_ref() {
        let java =
            crate::api::jre::check_jre(std::path::PathBuf::from(java)).await;

        if let Ok(java) = java {
            return Ok(Some(java));
        }
    }

    let key = version_info
        .java_version
        .as_ref()
        .map_or(8, |it| it.major_version);

    let state = State::get().await?;

    let java_version = JavaVersion::get(key, &state.pool).await?;

    Ok(java_version)
}

pub async fn get_loader_version_from_profile(
    game_version: &str,
    loader: ModLoader,
    loader_version: Option<&str>,
) -> crate::Result<Option<LoaderVersion>> {
    if loader == ModLoader::Vanilla {
        return Ok(None);
    }

    let version = loader_version.unwrap_or("latest");

    let filter = |it: &LoaderVersion| match version {
        "latest" => true,
        "stable" => it.stable,
        id => it.id == *id,
    };

    let versions =
        crate::api::metadata::get_loader_versions(loader.as_meta_str()).await?;

    if let Some(loaders) =
        loader_versions_for_game_version(&versions, game_version)
    {
        let loader_version =
            loaders
                .iter()
                .find(|x| filter(x))
                .or(if version == "stable" {
                    loaders.first()
                } else {
                    None
                });

        Ok(loader_version.cloned())
    } else {
        Ok(None)
    }
}

fn loader_versions_for_game_version<'a>(
    manifest: &'a Manifest,
    game_version: &str,
) -> Option<&'a [LoaderVersion]> {
    let version = manifest.game_versions.iter().find(|x| {
        x.id.replace(daedalus::modded::DUMMY_REPLACE_STRING, game_version)
            == game_version
    })?;

    if let Some(version_group) = &version.version_group {
        manifest
            .version_groups
            .iter()
            .find(|group| group.id == *version_group)
            .map(|group| group.loaders.as_slice())
    } else {
        Some(version.loaders.as_slice())
    }
}

pub(crate) async fn resolve_java_for_launch(
    context: &InstanceLaunchContext,
) -> crate::Result<JavaVersion> {
    let state = State::get().await?;
    let content_set = &context.applied_content_set;
    let (minecraft, version_index) =
        resolve_minecraft_manifest(&content_set.game_version, &state).await?;
    let version = &minecraft.versions[version_index];

    let mut loader_version = get_loader_version_from_profile(
        &content_set.game_version,
        content_set.loader,
        content_set.loader_version.as_deref(),
    )
    .await?;

    if content_set.loader != ModLoader::Vanilla && loader_version.is_none() {
        loader_version = get_loader_version_from_profile(
            &content_set.game_version,
            content_set.loader,
            Some("stable"),
        )
        .await?;
    }

    let version_info = download::download_version_info(
        &state,
        version,
        loader_version.as_ref(),
        None,
        None,
        None,
    )
    .await?;

    let key = version_info
        .java_version
        .as_ref()
        .map_or(8, |it| it.major_version);
    let (java_path, set_java) = if let Some(java_version) =
        get_java_version_from_launch_context(context, &version_info).await?
    {
        (PathBuf::from(java_version.path), false)
    } else {
        (crate::api::jre::auto_install_java(key).await?, true)
    };

    let java_version = crate::api::jre::check_jre(java_path).await?;

    if set_java {
        java_version.upsert(&state.pool).await?;
    }

    Ok(java_version)
}

/// Resolves the Minecraft version manifest and finds the index for the given
/// game version. If the version isn't found in the cache, forces a manifest
/// refresh to pick up newly-released versions.
pub async fn resolve_minecraft_manifest(
    game_version: &str,
    state: &State,
) -> crate::Result<(d::minecraft::VersionManifest, usize)> {
    let minecraft = crate::api::metadata::get_minecraft_versions().await?;

    if let Some(idx) = minecraft
        .versions
        .iter()
        .position(|it| it.id == game_version)
    {
        return Ok((minecraft, idx));
    }

    // Version not found in cache — force a manifest refresh in case it was
    // released after the cache was populated.
    let refreshed = crate::state::CachedEntry::get_minecraft_manifest(
        Some(crate::state::CacheBehaviour::MustRevalidate),
        &state.pool,
        &state.api_semaphore,
    )
    .await?
    .ok_or_else(|| {
        crate::ErrorKind::NoValueFor("minecraft versions".to_string())
    })?;

    let idx = refreshed
        .versions
        .iter()
        .position(|it| it.id == game_version)
        .ok_or(crate::ErrorKind::LauncherError(format!(
            "Invalid game version: {game_version}"
        )))?;

    Ok((refreshed, idx))
}

async fn get_instance_full_path(instance_path: &str) -> crate::Result<PathBuf> {
    let state = State::get().await?;
    let instances_dir = state.directories.instances_dir();
    let full_path = io::canonicalize(instances_dir.join(instance_path))?;
    Ok(full_path)
}

pub async fn install_minecraft_with_reporter(
    context: &InstanceLaunchContext,
    repairing: bool,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<()> {
    let instance = &context.instance;
    let content_set = &context.applied_content_set;
    let phase_details = InstallPhaseDetails::Minecraft {
        game_version: content_set.game_version.clone(),
        loader: content_set.loader,
    };
    let loading_bar = if reporter.is_none() {
        Some(
            init_loading(
                LoadingBarType::MinecraftDownload {
                    // If we are downloading minecraft for a profile, provide its name and uuid
                    instance_name: instance.name.clone(),
                    instance_id: instance.id.clone(),
                },
                100.0,
                "Downloading Minecraft",
            )
            .await?,
        )
    } else {
        None
    };

    let state = State::get().await?;
    let previous_install_stage = instance.install_stage;

    crate::state::instances::commands::set_instance_install_stage(
        &instance.id,
        InstanceInstallStage::MinecraftInstalling,
        &state.pool,
    )
    .await?;
    emit_instance(&instance.id, InstancePayloadType::Edited).await?;

    let result = async {
    let instance_path = get_instance_full_path(&instance.path).await?;
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::ResolvingMinecraft,
                None,
                phase_details.clone(),
            )
            .await?;
    }

    if content_set.loader == ModLoader::Bedrock {
        if let Some(reporter) = &reporter {
            reporter
                .update(
                    InstallPhaseId::DownloadingMinecraft,
                    None,
                    phase_details.clone(),
                )
                .await?;
        }

        let versions = crate::api::bedrock::fetch_bedrock_versions().await?;
        let bedrock_version = versions
            .into_iter()
            .find(|v| v.version == content_set.game_version)
            .ok_or_else(|| {
                crate::ErrorKind::LauncherError(format!(
                    "Bedrock version {} not found",
                    content_set.game_version
                ))
            })?;

        let dummy_bar;
        let effective_bar = if let Some(ref bar) = loading_bar {
            bar
        } else {
            dummy_bar = init_loading(
                LoadingBarType::MinecraftDownload {
                    instance_name: instance.name.clone(),
                    instance_id: instance.id.clone(),
                },
                100.0,
                "Downloading Bedrock",
            )
            .await?;
            &dummy_bar
        };

        #[cfg(windows)]
        {
            if bedrock_version.is_gdk {
                crate::api::bedrock_preflight::check_and_install_gameinput(effective_bar).await?;
            } else {
                crate::api::bedrock_preflight::check_developer_mode()?;
                crate::api::bedrock_preflight::check_and_install_vclibs(effective_bar).await?;
            }
        }

        if bedrock_version.identifier.starts_with("http") {
            let lower_id = bedrock_version.identifier.to_lowercase();
            let extension = if lower_id.ends_with(".msixvc") {
                "msixvc"
            } else if lower_id.ends_with(".appx") {
                "Appx"
            } else if lower_id.contains(".001") || lower_id.contains(".7z") {
                "7z"
            } else {
                "zip"
            };

            let filename = format!("bedrock-{}.{}", content_set.game_version, extension);
            let download_client = reqwest::Client::builder()
                .user_agent("bedringh-launcher/1.0")
                .build()
                .unwrap_or_default();

            let downloaded_file =
                crate::util::bedrock_fetch::download_bedrock_package(
                    &bedrock_version.identifier,
                    &filename,
                    &instance.name,
                    &instance.id,
                    effective_bar,
                    &download_client,
                    repairing,
                    reporter.as_ref(),
                    Some(&phase_details),
                )
                .await?;

            let versions_dir = state
                .directories
                .caches_dir()
                .join("versions")
                .join(format!("bedrock_{}", content_set.game_version));
            
            if extension == "zip" || extension == "msixvc" || extension == "7z" || extension == "Appx" {
                if let Some(reporter) = &reporter {
                    let _ = reporter
                        .update(
                            crate::install::model::InstallPhaseId::ExtractingOverrides,
                            Some(crate::install::model::InstallProgress {
                                current: 0,
                                total: 100,
                                secondary: None,
                            }),
                            phase_details.clone(),
                        )
                        .await;
                }

                crate::util::bedrock_extract::extract_bedrock_package(
                    downloaded_file,
                    versions_dir.clone(),
                    effective_bar,
                    &instance.name,
                    &instance.id,
                    reporter.as_ref(),
                    Some(&phase_details),
                )
                .await?;

                crate::util::bedrock_patch::patch_manifest(
                    &versions_dir,
                    effective_bar,
                    &instance.name,
                    &instance.id,
                )
                .await?;
            }
            
            // Part 7: Integrity Checks
            let has_manifest = versions_dir.join("AppxManifest.xml").exists();
            let has_exe = versions_dir.join("Minecraft.Windows.exe").exists();
            if !has_manifest && !has_exe {
                let _ = tokio::fs::remove_dir_all(&versions_dir).await;
                return Err(crate::ErrorKind::LauncherError(
                    "Интегритет не пройден: отсутствует AppxManifest.xml и Minecraft.Windows.exe. Архив возможно поврежден.".to_string()
                ).into());
            }

            crate::util::bedrock_patch::create_instance_skeleton(&instance.path)
                .await?;
        } else {
            return Err(crate::ErrorKind::LauncherError(format!(
                "Cannot download UWP version: no UpdateId or URL found for {}",
                content_set.game_version
            )).into());
        }

        crate::state::instances::commands::set_instance_install_stage(
            &instance.id,
            InstanceInstallStage::Installed,
            &state.pool,
        )
        .await?;
        emit_instance(&instance.id, InstancePayloadType::Edited).await?;

        if let Some(reporter) = &reporter {
            let _ = reporter
                .update(
                    crate::install::model::InstallPhaseId::Finalizing,
                    None,
                    phase_details.clone(),
                )
                .await;
        }
        if let Some(loading_bar) = &loading_bar {
            emit_loading(loading_bar, 100.0, Some("Finished installing"))?;
        }

        return Ok::<(), crate::Error>(());
    }

    if content_set.loader == ModLoader::Horizon {
        return horizon::install_horizon(
            &state,
            instance,
            content_set,
            loading_bar.as_ref(),
            reporter.as_ref(),
            &phase_details,
        )
        .await;
    }

    let (minecraft, version_index) =
        resolve_minecraft_manifest(&content_set.game_version, &state).await?;
    let version = &minecraft.versions[version_index];
    let minecraft_updated = version_index
        <= minecraft
            .versions
            .iter()
            .position(|x| x.id == "22w16a")
            .unwrap_or(0);

    if content_set.loader != ModLoader::Vanilla
        && let Some(reporter) = &reporter
    {
        reporter
            .update(
                InstallPhaseId::ResolvingLoader,
                None,
                phase_details.clone(),
            )
            .await?;
    }

    let mut loader_version = get_loader_version_from_profile(
        &content_set.game_version,
        content_set.loader,
        content_set.loader_version.as_deref(),
    )
    .await?;

    // If no loader version is selected, try to select the stable version!
    if content_set.loader != ModLoader::Vanilla && loader_version.is_none() {
        loader_version = get_loader_version_from_profile(
            &content_set.game_version,
            content_set.loader,
            Some("stable"),
        )
        .await?;

        crate::state::instances::commands::set_applied_content_set_loader_version(
            &instance.id,
            loader_version.as_ref().map(|x| x.id.as_str()),
            &state.pool,
        )
        .await?;
    }

    let version_jar =
        loader_version.as_ref().map_or(version.id.clone(), |it| {
            format!("{}-{}", version.id.clone(), it.id.clone())
        });

    // Download version info (5)
    let mut version_info = download::download_version_info(
        &state,
        version,
        loader_version.as_ref(),
        Some(repairing),
        loading_bar.as_ref(),
        reporter.as_ref(),
    )
    .await?;

    let key = version_info
        .java_version
        .as_ref()
        .map_or(8, |it| it.major_version);
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::PreparingJava,
                Some(InstallProgress {
                    current: 0,
                    total: 4,
                    secondary: None,
                }),
                InstallPhaseDetails::Java {
                    major_version: key,
                    step: InstallJavaStep::Resolving,
                },
            )
            .await?;
    }
    let (java_version, set_java) = if let Some(java_version) =
        get_java_version_from_launch_context(context, &version_info).await?
    {
        (std::path::PathBuf::from(java_version.path), false)
    } else {
        let path = if let Some(reporter) = &reporter {
            crate::api::jre::auto_install_java_with_reporter(
                key,
                reporter.clone(),
            )
            .await?
        } else {
            crate::api::jre::auto_install_java_with_loading(key, true).await?
        };

        (path, true)
    };

    // Test jre version
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::PreparingJava,
                Some(InstallProgress {
                    current: 4,
                    total: 4,
                    secondary: None,
                }),
                InstallPhaseDetails::Java {
                    major_version: key,
                    step: InstallJavaStep::Validating,
                },
            )
            .await?;
    }
    let java_version = crate::api::jre::check_jre(java_version.clone()).await?;

    if set_java {
        java_version.upsert(&state.pool).await?;
    }

    // Download minecraft (5-90)
    if let Some(reporter) = &reporter {
        reporter
            .update(
                InstallPhaseId::DownloadingMinecraft,
                None,
                phase_details.clone(),
            )
            .await?;
    }
    Box::pin(download::download_minecraft(
        &state,
        &version_info,
        loading_bar.as_ref(),
        &java_version.architecture,
        repairing,
        minecraft_updated,
        reporter.clone(),
        phase_details.clone(),
    ))
    .await?;

    let client_path = state
        .directories
        .version_dir(&version_jar)
        .join(format!("{version_jar}.jar"));
    if let Some(processors) = &version_info.processors {
        let libraries_dir = state.directories.libraries_dir();

        if let Some(ref mut data) = version_info.data {
            processor_rules! {
                data;
                "SIDE":
                    client => "client",
                    server => "";
                "MINECRAFT_JAR" :
                    client => client_path.to_string_lossy(),
                    server => "";
                "MINECRAFT_VERSION":
                    client => content_set.game_version.clone(),
                    server => "";
                "ROOT":
                    client => instance_path.to_string_lossy(),
                    server => "";
                "LIBRARY_DIR":
                    client => libraries_dir.to_string_lossy(),
                    server => "";
            }

            if let Some(loading_bar) = &loading_bar {
                emit_loading(
                    loading_bar,
                    0.0,
                    Some("Running forge processors"),
                )?;
            }
            let total_length = processors.len();
            if let Some(reporter) = &reporter {
                reporter
                    .update(
                        InstallPhaseId::RunningLoaderProcessors,
                        Some(InstallProgress {
                            current: 0,
                            total: total_length as u64,
                            secondary: None,
                        }),
                        phase_details.clone(),
                    )
                    .await?;
            }

            // Forge processors (90-100)
            for (index, processor) in processors.iter().enumerate() {
                if let Some(sides) = &processor.sides
                    && !sides.contains(&String::from("client"))
                {
                    if let Some(reporter) = &reporter {
                        reporter
                            .update(
                                InstallPhaseId::RunningLoaderProcessors,
                                Some(InstallProgress {
                                    current: (index + 1) as u64,
                                    total: total_length as u64,
                                    secondary: None,
                                }),
                                phase_details.clone(),
                            )
                            .await?;
                    }
                    continue;
                }

                let cp = {
                    let mut cp = processor.classpath.clone();
                    cp.push(processor.jar.clone());
                    cp
                };

                let child = Command::new(&java_version.path)
                    .arg("-cp")
                    .arg(args::get_class_paths_jar(
                        &libraries_dir,
                        &cp,
                        &java_version.architecture,
                    )?)
                    .arg(
                        args::get_processor_main_class(args::get_lib_path(
                            &libraries_dir,
                            &processor.jar,
                            false,
                        )?)
                        .await?
                        .ok_or_else(|| {
                            crate::ErrorKind::LauncherError(format!(
                                "Could not find processor main class for {}",
                                processor.jar
                            ))
                        })?,
                    )
                    .args(args::get_processor_arguments(
                        &libraries_dir,
                        &processor.args,
                        data,
                    )?)
                    .output()
                    .await
                    .map_err(|e| IOError::with_path(e, &java_version.path))
                    .map_err(|err| {
                        crate::ErrorKind::LauncherError(format!(
                            "Error running processor: {err}",
                        ))
                    })?;

                if !child.status.success() {
                    return Err(crate::ErrorKind::LauncherError(format!(
                        "Processor error: {}",
                        String::from_utf8_lossy(&child.stderr)
                    ))
                    .as_error());
                }

                if let Some(loading_bar) = &loading_bar {
                    emit_loading(
                        loading_bar,
                        30.0 / total_length as f64,
                        Some(&format!(
                            "Running forge processor {index}/{total_length}"
                        )),
                    )?;
                }
                if let Some(reporter) = &reporter {
                    reporter
                        .update(
                            InstallPhaseId::RunningLoaderProcessors,
                            Some(InstallProgress {
                                current: (index + 1) as u64,
                                total: total_length as u64,
                                secondary: None,
                            }),
                            phase_details.clone(),
                        )
                        .await?;
                }
            }
        }
    }

    let protocol_version = read_protocol_version_from_jar(client_path).await?;

    crate::state::instances::commands::set_applied_content_set_protocol_version(
        &instance.id,
        protocol_version,
        &state.pool,
    )
    .await?;
	if reporter.is_none() {
		crate::state::instances::commands::set_instance_install_stage(
			&instance.id,
			InstanceInstallStage::Installed,
			&state.pool,
		)
		.await?;
		emit_instance(&instance.id, InstancePayloadType::Edited).await?;
	}
    if let Some(loading_bar) = &loading_bar {
        emit_loading(loading_bar, 1.0, Some("Finished installing"))?;
    }

    Ok::<(), crate::Error>(())
    }
    .await;

    if result.is_err() {
        if let Err(error) =
            crate::state::instances::commands::set_instance_install_stage(
                &instance.id,
                previous_install_stage,
                &state.pool,
            )
            .await
        {
            tracing::error!(
                "Failed to restore install stage for instance {}: {error}",
                instance.id
            );
        } else if let Err(error) =
            emit_instance(&instance.id, InstancePayloadType::Edited).await
        {
            tracing::error!(
                "Failed to emit restored install stage for instance {}: {error}",
                instance.id
            );
        }
    }

    result
}

pub async fn install_minecraft_for_instance_id_with_reporter(
    instance_id: &str,
    repairing: bool,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<()> {
    let state = State::get().await?;
    let context =
        crate::state::instances::commands::get_instance_launch_context(
            instance_id,
            &state.pool,
        )
        .await?
        .ok_or_else(|| {
            crate::ErrorKind::OtherError(format!(
                "Tried to install a nonexistent or unloaded instance {instance_id}!"
            ))
        })?;

    install_minecraft_with_reporter(&context, repairing, reporter).await
}

pub(crate) async fn refresh_installed_version_info(
    state: &State,
) -> crate::Result<()> {
    let catalog = crate::state::CachedEntry::get_minecraft_manifest(
        Some(crate::state::CacheBehaviour::MustRevalidate),
        &state.pool,
        &state.api_semaphore,
    )
    .await?
    .ok_or_else(|| {
        crate::ErrorKind::LauncherError("No minecraft versions".to_string())
    })?;

    let mut refreshed = std::collections::HashSet::new();
    for metadata in
        crate::state::instances::commands::list_instances(&state.pool).await?
    {
        if metadata.instance.install_stage != InstanceInstallStage::Installed {
            continue;
        }
        let content_set = metadata.applied_content_set;
        if content_set.loader == ModLoader::Bedrock || content_set.loader == ModLoader::Horizon {
            continue;
        }
        let Some(version) = catalog
            .versions
            .iter()
            .find(|it| it.id == content_set.game_version.as_str())
        else {
            continue;
        };
        let Ok(loader) = get_loader_version_from_profile(
            &content_set.game_version,
            content_set.loader,
            content_set.loader_version.as_deref(),
        )
        .await
        else {
            continue;
        };
        let version_id = loader.as_ref().map_or(version.id.to_string(), |it| {
            format!("{}-{}", version.id, it.id)
        });
        if !refreshed.insert(version_id) {
            continue;
        }
        if let Err(error) = download::download_version_info(
            state,
            version,
            loader.as_ref(),
            Some(false),
            None,
            None,
        )
        .await
        {
            tracing::warn!(
                "Failed to refresh version info for {}: {error}",
                version.id
            );
        }
    }

    Ok(())
}

pub async fn read_protocol_version_from_jar(
    path: PathBuf,
) -> crate::Result<Option<u32>> {
    Ok(read_game_version_metadata_from_jar(&path)
        .await?
        .and_then(|data| data.protocol_version))
}

#[derive(Deserialize, Debug)]
pub(crate) struct GameVersionMetadata {
    pub(crate) protocol_version: Option<u32>,
    pub(crate) world_version: Option<u32>,
}

/// Reads the game's embedded metadata, available from snapshot 18w47b onward.
pub(crate) async fn read_game_version_metadata_from_jar(
    path: &std::path::Path,
) -> crate::Result<Option<GameVersionMetadata>> {
    let zip = async_zip::tokio::read::fs::ZipFileReader::new(path).await?;
    let Some(entry_index) = zip
        .file()
        .entries()
        .iter()
        .position(|x| matches!(x.filename().as_str(), Ok("version.json")))
    else {
        return Ok(None);
    };

    let mut data = vec![];
    zip.reader_with_entry(entry_index)
        .await?
        .read_to_end_checked(&mut data)
        .await?;
    Ok(Some(serde_json::from_slice(&data)?))
}

fn link_project_and_version(
    link: &InstanceLink,
) -> (Option<&String>, Option<&String>) {
    match link {
        InstanceLink::ModrinthModpack {
            project_id,
            version_id,
        } => (Some(project_id), Some(version_id)),
        InstanceLink::ServerProject { project_id } => (Some(project_id), None),
        InstanceLink::ServerProjectModpack {
            server_project_id,
            content_version_id,
            ..
        } => (Some(server_project_id), Some(content_version_id)),
        InstanceLink::ImportedModpack {
            project_id,
            version_id,
            ..
        } => (project_id.as_ref(), version_id.as_ref()),
        InstanceLink::Unmanaged
        | InstanceLink::ModrinthHosting { .. }
        | InstanceLink::SharedInstance { .. } => (None, None),
    }
}

async fn sync_launch_skin(
    instance_dir: &std::path::Path,
    libraries_dir: &std::path::Path,
    credentials: &Credentials,
) {
    let username = credentials.offline_profile.name.clone();
    let client = &*crate::api::minecraft_skins::KL_CLIENT;

    if bedringh::is_bedringh_user(&credentials.access_token, &credentials.refresh_token) {
        if let Ok(sres) = client.get(format!("https://mc-heads.net/skin/{}", username)).send().await {
            if sres.status().is_success() {
                if let Ok(sb) = sres.bytes().await {
                    if !sb.is_empty() {
                        klauncher::restore_bedringh_csl(instance_dir);
                        bedringh::sync_skin_to_instance(
                            instance_dir,
                            Some(libraries_dir),
                            &username,
                            &sb,
                            None,
                        );
                    }
                }
            }
        }
    } else if klauncher::is_klauncher_user(&credentials.access_token, &credentials.refresh_token) {
        // KLauncher handles skins natively through KLauncher Authlib.
        // Clean up CustomSkinLoader and old LocalSkin files so they do not conflict or display Bedringh skin.
        klauncher::cleanup_klauncher_instance(instance_dir);
        klauncher::ensure_klauncher_config();
        klauncher::ensure_envyworld_server(instance_dir).await;
    } else if elyby::is_elyby_user(&credentials.access_token, &credentials.refresh_token) {
        let skin_url = format!("http://skinsystem.ely.by/textures/skins/{}.png", username);
        if let Ok(res) = client.get(&skin_url).send().await {
            if res.status().is_success() {
                if let Ok(skin_bytes) = res.bytes().await {
                    let mut cape_bytes = None;
                    let cape_url = format!("http://skinsystem.ely.by/cloaks/{}.png", username);
                    if let Ok(cres) = client.get(&cape_url).send().await {
                        if cres.status().is_success() {
                            if let Ok(cb) = cres.bytes().await {
                                if !cb.is_empty() {
                                    cape_bytes = Some(cb);
                                }
                            }
                        }
                    }
                    bedringh::sync_skin_to_instance(
                        instance_dir,
                        Some(libraries_dir),
                        &username,
                        &skin_bytes,
                        cape_bytes.as_deref().map(|b| b.as_ref()),
                    );
                }
            }
        }
    } else if !credentials.refresh_token.starts_with("M.") {
        // Pure Offline account
        let mut found = false;
        if let Ok(sres) = client.get(format!("https://mc-heads.net/skin/{}", username)).send().await {
            if sres.status().is_success() {
                if let Ok(sb) = sres.bytes().await {
                    if !sb.is_empty() {
                        bedringh::sync_skin_to_instance(
                            instance_dir,
                            Some(libraries_dir),
                            &username,
                            &sb,
                            None,
                        );
                        found = true;
                    }
                }
            }
        }
        if !found {
            bedringh::clear_skin_from_instance(instance_dir, &username);
        }
    }
}

#[tracing::instrument(skip_all)]
#[allow(clippy::too_many_arguments)]
pub async fn launch_minecraft(
    java_args: &[String],
    env_args: &[(String, String)],
    mc_set_options: &[(String, String)],
    wrapper: &Option<String>,
    sandbox_settings: &SandboxSettings,
    memory: &MemorySettings,
    resolution: &WindowSize,
    credentials: &Credentials,
    post_exit_hook: Option<String>,
    context: &InstanceLaunchContext,
    mut quick_play_type: QuickPlayType,
) -> crate::Result<ProcessMetadata> {
    let instance = &context.instance;
    let content_set = &context.applied_content_set;

    if instance.install_stage == InstanceInstallStage::PackInstalling
        || instance.install_stage == InstanceInstallStage::MinecraftInstalling
    {
        return Err(crate::ErrorKind::LauncherError(
            "Instance is still installing".to_string(),
        )
        .into());
    }

    if instance.install_stage != InstanceInstallStage::Installed {
        return Err(crate::ErrorKind::LauncherError(
            "Instance is not installed; start an install job first".to_string(),
        )
        .into());
    }

    // Bedrock Edition instances use a completely separate launch path
    // (no Java, no Minecraft manifest, UWP/GDK packaging).
    if content_set.loader == ModLoader::Bedrock {
        return bedrock::launch_bedrock(context).await;
    }

    if content_set.loader == ModLoader::Horizon {
        return horizon::launch_horizon(context).await;
    }

    let state = State::get().await?;

    let instance_path = get_instance_full_path(&instance.path).await?;

    let (minecraft, version_index) =
        resolve_minecraft_manifest(&content_set.game_version, &state).await?;
    let version = &minecraft.versions[version_index];
    let minecraft_updated = version_index
        <= minecraft
            .versions
            .iter()
            .position(|x| x.id == "22w16a")
            .unwrap_or(0);

    let loader_version = get_loader_version_from_profile(
        &content_set.game_version,
        content_set.loader,
        content_set.loader_version.as_deref(),
    )
    .await?;

    if content_set.loader != ModLoader::Vanilla && loader_version.is_none() {
        return Err(crate::ErrorKind::LauncherError(format!(
            "No loader version selected for {}",
            content_set.loader.as_str()
        ))
        .into());
    }

    let version_jar =
        loader_version.as_ref().map_or(version.id.clone(), |it| {
            format!("{}-{}", version.id.clone(), it.id.clone())
        });

    let mut version_info = download::download_version_info(
        &state,
        version,
        loader_version.as_ref(),
        None,
        None,
        None,
    )
    .await?;
    if version_info.logging.is_none() {
        let requires_logging_info = version_index
            <= minecraft
                .versions
                .iter()
                .position(|x| x.id == "13w39a")
                .unwrap_or(0);
        if requires_logging_info {
            version_info = download::download_version_info(
                &state,
                version,
                loader_version.as_ref(),
                Some(true),
                None,
                None,
            )
            .await?;
        }
    }

    let _ =
        download_log_config(&state, &version_info, None, false, None).await?;

    let java_version =
        get_java_version_from_launch_context(context, &version_info)
            .await?
            .ok_or_else(|| {
                crate::ErrorKind::LauncherError(
                    "Missing correct java installation".to_string(),
                )
            })?;

    // Test jre version
    let java_version =
        crate::api::jre::check_jre(java_version.path.clone().into()).await?;

    let missing_path = download::missing_or_invalid_runtime_file(
        &state,
        &version_info,
        &java_version.architecture,
        minecraft_updated,
    )
    .await?;
    let stale_assets_index = missing_path.is_none()
        && !download::assets_index_is_current(&state, &version_info).await;
    if missing_path.is_some() || stale_assets_index {
        tracing::info!(
            instance_id = %instance.id,
            path = ?missing_path,
            stale_assets_index,
            "Restoring missing or mismatched Minecraft runtime files before launch"
        );
        if let Err(error) =
            install_minecraft_with_reporter(context, false, None).await
        {
            if missing_path.is_some() {
                return Err(error);
            }
            tracing::warn!(
                instance_id = %instance.id,
                ?error,
                "Could not refresh the assets index, launching with the cached copy"
            );
        }
    }

    let client_path = state
        .directories
        .version_dir(&version_jar)
        .join(format!("{version_jar}.jar"));

    let args = version_info.arguments.clone().unwrap_or_default();
    let wrapper: Option<Vec<String>> = match wrapper {
        Some(hook) => {
            let cmd = shlex::split(hook).ok_or_else(|| {
                crate::ErrorKind::LauncherError(format!(
                    "Invalid wrapper command: {hook}",
                ))
            })?;
            if cmd.is_empty() {
                return Err(crate::ErrorKind::LauncherError(
                    "Empty wrapper command".to_owned(),
                )
                .into());
            }
            Some(cmd)
        }
        None => None,
    };

    let env_args = Vec::from(env_args);

    // Check if instance has a running process, and reject running the command if it does
    // Done late so a quick double call doesn't launch two instances
    let existing_processes = process::get_by_instance_id(&instance.id).await?;
    if let Some(process) = existing_processes.first() {
        return Err(crate::ErrorKind::LauncherError(format!(
            "Instance {} is already running as process {}",
            instance.id, process.uuid
        ))
        .as_error());
    }

    let natives_dir = state.directories.version_natives_dir(&version_jar);
    if !natives_dir.exists() {
        io::create_dir_all(&natives_dir).await?;
    }

    #[cfg(target_os = "windows")]
    {
        let mesa_temp = std::path::Path::new(r"C:\Users\evgenij\AppData\Local\Temp\mesa\x64");
        if mesa_temp.exists() {
            let opengl32 = mesa_temp.join("opengl32.dll");
            let gallium = mesa_temp.join("libgallium_wgl.dll");
            let java_path = std::path::Path::new(&java_version.path);
            if opengl32.exists() {
                let _ = std::fs::copy(&opengl32, natives_dir.join("opengl32.dll"));
                if let Some(parent) = java_path.parent() {
                    let _ = std::fs::copy(&opengl32, parent.join("opengl32.dll"));
                }
            }
            if gallium.exists() {
                let _ = std::fs::copy(&gallium, natives_dir.join("libgallium_wgl.dll"));
                if let Some(parent) = java_path.parent() {
                    let _ = std::fs::copy(&gallium, parent.join("libgallium_wgl.dll"));
                }
            }
        }
    }

    let quick_play_version =
        QuickPlayVersion::find_version(version_index, &minecraft.versions);
    tracing::debug!(
        "Found QuickPlayVersion for {}: {quick_play_version:?}",
        content_set.game_version
    );
    if let QuickPlayType::Server(address) = &mut quick_play_type
        && quick_play_version.server >= QuickPlayServerVersion::BuiltinLegacy
    {
        // Record last-played for the original server address immediately so
        // recent-worlds can match without DNS/SRV resolution.
        let original = match address {
            ServerAddress::Unresolved(address) => parse_server_address(address)
                .ok()
                .map(|(h, p)| (h.to_owned(), p)),
            ServerAddress::Resolved {
                original_host,
                original_port,
                ..
            } => Some((original_host.clone(), *original_port)),
        };
        if let Some((host, port)) = original
            && let Err(e) = (JoinLogEntry {
                instance_id: instance.id.clone(),
                host,
                port,
                join_time: Utc::now(),
            })
            .upsert(&state.pool)
            .await
        {
            tracing::warn!("Failed to write server join log entry: {e}");
        }

        address.resolve().await?;
    }

    let (main_class_keep_alive, main_class_path) =
        get_resource_file!(env "JAVA_JARS_DIR" / "theseus.jar")?;

    let rpc_server = RpcServerBuilder::new().launch().await?;

    let _ = tokio::time::timeout(
        std::time::Duration::from_millis(2500),
        sync_launch_skin(&instance_path, &state.directories.libraries_dir(), credentials),
    )
    .await;

    let raw_cp = args::get_class_paths(
        &state.directories.libraries_dir(),
        version_info.libraries.as_slice(),
        &[&main_class_path, &client_path],
        &java_version.architecture,
        minecraft_updated,
    )?;
    let is_kl = klauncher::is_klauncher_user(&credentials.access_token, &credentials.refresh_token);
    let is_tl = tlauncher::is_tlauncher_user(&credentials.access_token, &credentials.refresh_token);
    let settings = crate::state::Settings::get(&state.pool).await.ok();
    let use_klmaster = settings.as_ref().and_then(|s| s.feature_flags.get(&crate::state::FeatureFlag::KLauncherKLMaster).copied()).unwrap_or(true);
    let use_klmaster_always = settings.as_ref().and_then(|s| s.feature_flags.get(&crate::state::FeatureFlag::KLauncherKLMasterAlways).copied()).unwrap_or(false);
    let use_skins = settings.as_ref().and_then(|s| s.feature_flags.get(&crate::state::FeatureFlag::KLauncherSkinSystem).copied()).unwrap_or(true);

    if (is_kl && use_klmaster) || use_klmaster_always {
        klauncher::inject_klmaster_mod(
            &state.directories.libraries_dir(),
            &instance_path,
            content_set.loader,
            &content_set.game_version,
        );
    }

    let classpath_str = if is_kl && use_skins {
        klauncher::prepare_klauncher_authlib(
            &state.directories.libraries_dir(),
            &raw_cp,
            &content_set.game_version,
        )
    } else if is_tl {
        tlauncher::prepare_tlauncher_authlib(&state.directories.libraries_dir(), &raw_cp)
    } else {
        raw_cp
    };

    let classpath: Vec<PathBuf> = std::env::split_paths(&classpath_str)
        .filter(|p| p != &main_class_path)
        .collect();

    let mut extra_jvm_args = Vec::from(java_args);
    if bedringh::is_bedringh_user(&credentials.access_token, &credentials.refresh_token) {
        if let (Some(injector_path), Some(local_port)) = (
            external_auth_libraries::resolve_authlib_for_provider(
                &state.directories.libraries_dir(),
                "offline",
                &state.pool,
            )
            .await,
            bedringh::ensure_local_yggdrasil_server().await,
        ) {
            tracing::info!(
                "Injecting local Yggdrasil authlib-injector on http://127.0.0.1:{}",
                local_port
            );
            extra_jvm_args.push(format!(
                "-javaagent:{}=http://127.0.0.1:{}",
                injector_path.to_string_lossy(),
                local_port
            ));
        } else {
            tracing::info!("Launching offline/Bedringh account with local CustomSkinLoader skin support");
        }
        if version_jar == "1.16.4" || version_jar == "1.16.5" {
            let invalid_url = "https://invalid.invalid";
            extra_jvm_args.push("-Dminecraft.api.env=custom".to_string());
            extra_jvm_args.push(format!("-Dminecraft.api.auth.host={invalid_url}"));
            extra_jvm_args.push(format!("-Dminecraft.api.account.host={invalid_url}"));
            extra_jvm_args.push(format!("-Dminecraft.api.session.host={invalid_url}"));
            extra_jvm_args.push(format!("-Dminecraft.api.services.host={invalid_url}"));
        }
    } else if elyby::is_elyby_user(&credentials.access_token, &credentials.refresh_token) {
        if let Some(injector_path) = external_auth_libraries::resolve_authlib_for_provider(
            &state.directories.libraries_dir(),
            "elyby",
            &state.pool,
        )
        .await
        {
            tracing::info!("Injecting Ely.by authlib-injector Java agent: {:?}", injector_path);
            extra_jvm_args.push(format!("-javaagent:{}={}", injector_path.to_string_lossy(), elyby::ELYBY_AUTHLIB_API));
        } else {
            tracing::warn!("Failed to prepare authlib-injector for Ely.by!");
        }
    } else if is_kl {
        if content_set.loader == ModLoader::Vanilla {
            if let Some(agent_path) = klauncher::prepare_klagent(&state.directories.libraries_dir()) {
                tracing::info!("Injecting KLAgent Java agent for Vanilla: {:?}", agent_path);
                extra_jvm_args.push(format!("-javaagent:{}", agent_path.to_string_lossy()));
            }
        }
    }

    let raw_jvm_args = args::get_jvm_arguments(
        args.get(&d::minecraft::ArgumentType::Jvm)
            .map(|x| x.as_slice()),
        &natives_dir,
        &state.directories.libraries_dir(),
        &state.directories.log_configs_dir(),
        &classpath_str,
        &main_class_path,
        &version_jar,
        *memory,
        extra_jvm_args,
        &java_version.architecture,
        java_version.parsed_version,
        &quick_play_type,
        quick_play_version,
        version_info
            .logging
            .as_ref()
            .and_then(|x| x.get(&LoggingSide::Client)),
        rpc_server.address(),
        is_kl,
    )?;

    // `setup_minecraft_command` handles classpath, natives, and log4j config itself
    let mut jvm_args = Vec::with_capacity(raw_jvm_args.len());
    let mut skip_next = false;
    for arg in raw_jvm_args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg == "-cp" || arg == "-classpath" {
            skip_next = true;
            continue;
        }
        if arg.starts_with("-Djava.library.path=")
            || arg.starts_with("-Dlog4j.configurationFile=")
        {
            continue;
        }
        jvm_args.push(arg);
    }

    let sandboxed = sandbox::should_sandbox(
        sandbox_settings,
        &content_set.id,
        &state.pool,
    )
    .await?;
    if sandboxed && wrapper.is_some() {
        return Err(crate::ErrorKind::LauncherError(
            "Custom wrapper hooks are not supported for sandboxed launches. Remove the wrapper or turn off sandboxing for this instance."
                .to_owned(),
        )
        .into());
    }
    let sandbox_env = sandbox::select_env(&state, sandboxed)?;
    tracing::info!(instance_id = %instance.id, sandboxed, "Resolved sandbox for launch");

    let sandbox_session = sandbox::prepare_session(
        credentials.offline_profile.id,
        credentials.access_token.clone(),
        sandboxed,
    );
    let mut sandboxed_credentials = credentials.clone();
    sandboxed_credentials.access_token = sandbox_session.access_token.clone();

    let game_args = args::get_minecraft_arguments(
        args.get(&d::minecraft::ArgumentType::Game)
            .map(|x| x.as_slice()),
        version_info.minecraft_arguments.as_deref(),
        &sandboxed_credentials,
        &version.id,
        &version_info.asset_index.id,
        &instance_path,
        &state.directories.assets_dir(),
        &version.type_,
        *resolution,
        &java_version.architecture,
        &quick_play_type,
        quick_play_version,
    )
    .await?;

    let command = sandbox::prepare_command(
        sandbox_session,
        sandbox::CommandInput {
            directories: &state.directories,
            java: &java_version,
            version_info: &version_info,
            version_jar: &version_jar,
            java_agent: main_class_path,
            classpath,
            rpc_address: rpc_server.address(),
            instance_path: instance_path.clone(),
            jvm_args,
            game_args,
            granted_paths: if sandboxed {
                sandbox::granted_paths(sandbox_settings)
            } else {
                sandbox::GrantedPaths::default()
            },
            allow_network: !sandboxed || sandbox_settings.allow_network,
        },
        &env_args,
    )?;

    if let Err(error) =
        crate::api::instance::reconcile_synced_packs(&instance.id).await
    {
        tracing::warn!(
            "Failed to reconcile synced packs before launching {}: {error}",
            instance.id
        );
    }

    if let Err(error) =
        crate::api::instance::sync_game_options_before_launch(&instance.id)
            .await
    {
        tracing::warn!(
            "Failed to reconcile game options before launching {}: {error}",
            instance.id
        );
    }

    crate::api::instance::apply_game_options_launcher_overrides(
        &instance.id,
        mc_set_options,
    )
    .await?;

    crate::state::instances::commands::set_instance_last_played(
        &instance.id,
        Utc::now(),
        &state.pool,
    )
    .await?;

    // If in tauri, and the 'minimize on launch' setting is enabled, minimize the window
    #[cfg(feature = "tauri")]
    {
        use crate::EventState;

        let window = EventState::get_main_window().await?;
        if let Some(window) = window {
            let settings = crate::state::Settings::get(&state.pool).await?;
            if settings.hide_on_process_start {
                window.minimize()?;
            }
        }
    }

    let _ = state
        .discord_rpc
        .set_activity(&format!("Playing {}", instance.name), true)
        .await;

    let _ = state
        .friends_socket
        .update_status(Some(instance.name.clone()))
        .await;

    // Create Minecraft child by inserting it into the state
    // This also spawns the process and prepares the subsequent processes
    let res = state
        .process_manager
        .insert_new_process(
            &instance.id,
            &instance.path,
            &instance.name,
            &sandbox_env,
            command,
            wrapper,
            post_exit_hook,
            env_args,
            state.directories.instance_logs_dir(&instance.path),
            version_info.logging.is_some(),
            main_class_keep_alive,
            rpc_server,
            &state,
            async |process: &ProcessMetadata, rpc_server| {
                let process_start_time = process.start_time.to_rfc3339();
                let instance_created_time = instance.created.to_rfc3339();
                let instance_modified_time = instance.modified.to_rfc3339();
                let (link_project_id, link_version_id) =
                    link_project_and_version(&context.link);
                let system_properties = [
                    ("modrinth.process.startTime", Some(&process_start_time)),
                    ("modrinth.profile.created", Some(&instance_created_time)),
                    ("modrinth.profile.icon", instance.icon_path.as_ref()),
                    ("modrinth.profile.link.project", link_project_id),
                    ("modrinth.profile.link.version", link_version_id),
                    (
                        "modrinth.profile.modified",
                        Some(&instance_modified_time),
                    ),
                    ("modrinth.profile.name", Some(&instance.name)),
                ];
                for (key, value) in system_properties {
                    let Some(value) = value else {
                        continue;
                    };
                    rpc_server
                        .call_method_2::<()>("set_system_property", key, value)
                        .await?;
                }
                rpc_server.call_method::<()>("launch").await?;
                Ok(())
            },
        )
        .await;

    if res.is_ok() {
        let is_kl = klauncher::is_klauncher_user(&credentials.access_token, &credentials.refresh_token)
            || instance.name.to_lowercase().contains("klvoice")
            || instance.name.to_lowercase().contains("envy");
        if is_kl {
            klauncher::start_klauncher_bridge(&instance.id, &credentials.offline_profile.name).await;
        }
    }

    res
}
