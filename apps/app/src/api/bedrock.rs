use crate::api::Result;
use theseus::bedrock::BedrockVersion;
use theseus::launcher::horizon::HorizonVersion;
use theseus::launcher::horizon_mods::{
    HorizonInstalledMod, HorizonModDetails, HorizonModSearchResponse,
};
use theseus::launcher::horizon_native::HorizonNativeStatus;

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("bedrock")
        .invoke_handler(tauri::generate_handler![
            fetch_bedrock_versions,
            fetch_horizon_versions,
            horizon_search_mods,
            horizon_get_mod_details,
            horizon_list_installed_mods,
            horizon_install_mod,
            horizon_toggle_mod,
            horizon_delete_mod,
            horizon_native_status,
            horizon_build_native_mods,
        ])
        .build()
}

#[tauri::command]
pub async fn fetch_bedrock_versions() -> Result<Vec<BedrockVersion>> {
    Ok(theseus::bedrock::fetch_bedrock_versions().await?)
}

#[tauri::command]
pub async fn fetch_horizon_versions() -> Result<Vec<HorizonVersion>> {
    Ok(theseus::launcher::horizon::fetch_horizon_versions().await?)
}

#[tauri::command]
pub async fn horizon_search_mods(
    query: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    sort: Option<String>,
    categories: Option<Vec<String>>,
) -> Result<HorizonModSearchResponse> {
    Ok(theseus::launcher::horizon_mods::search_mods(
        query, offset, limit, sort, categories,
    )
    .await)
}

#[tauri::command]
pub async fn horizon_get_mod_details(project_id: String) -> Result<HorizonModDetails> {
    Ok(theseus::launcher::horizon_mods::get_mod_details(&project_id).await?)
}

#[tauri::command]
pub async fn horizon_list_installed_mods(
    instance_path: String,
) -> Result<Vec<HorizonInstalledMod>> {
    Ok(theseus::launcher::horizon_mods::list_installed_mods(&instance_path).await?)
}

#[tauri::command]
pub async fn horizon_install_mod(
    instance_path: String,
    project_id: String,
    version: Option<String>,
) -> Result<HorizonInstalledMod> {
    Ok(
        theseus::launcher::horizon_mods::install_mod(&instance_path, &project_id, version)
            .await?,
    )
}

#[tauri::command]
pub async fn horizon_toggle_mod(
    instance_path: String,
    mod_id: String,
    enabled: bool,
) -> Result<()> {
    Ok(theseus::launcher::horizon_mods::toggle_mod(&instance_path, &mod_id, enabled).await?)
}

#[tauri::command]
pub async fn horizon_delete_mod(instance_path: String, mod_id: String) -> Result<()> {
    Ok(theseus::launcher::horizon_mods::delete_mod(&instance_path, &mod_id).await?)
}

#[tauri::command]
pub async fn horizon_native_status(instance_path: String) -> Result<HorizonNativeStatus> {
    Ok(theseus::launcher::horizon_native::get_native_status_by_path(&instance_path).await?)
}

#[tauri::command]
pub async fn horizon_build_native_mods(
    instance_id: String,
    instance_path: String,
) -> Result<HorizonNativeStatus> {
    Ok(
        theseus::launcher::horizon_native::build_native_client_by_path(
            &instance_id,
            &instance_path,
        )
        .await?,
    )
}
