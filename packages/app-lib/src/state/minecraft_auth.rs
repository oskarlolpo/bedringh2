use crate::ErrorKind;
use crate::util::fetch::INSECURE_REQWEST_CLIENT;
use base64::Engine;
use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, TimeZone, Utc};
use dashmap::DashMap;
use futures::TryStreamExt;
use heck::ToTitleCase;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::pkcs8::{DecodePrivateKey, EncodePrivateKey, LineEnding};
use rand::Rng;
use rand::rngs::OsRng;
use reqwest::header::HeaderMap;
use reqwest::{Response, StatusCode};
use serde::de::DeserializeOwned;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::json;
use sha2::Digest;
use std::borrow::Cow;
use std::collections::HashMap;
use std::future::Future;
use std::hash::{BuildHasherDefault, DefaultHasher};
use std::io;
use std::ops::Deref;
use std::sync::Arc;
use std::time::Instant;
use tokio::runtime::{Handle, RuntimeFlavor};
use tokio::sync::Mutex;
use tokio::task;
use url::Url;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub enum MinecraftAuthStep {
    GetDeviceToken,
    SisuAuthenticate,
    GetOAuthToken,
    RefreshOAuthToken,
    SisuAuthorize,
    XstsAuthorize,
    MinecraftToken,
    MinecraftEntitlements,
    MinecraftProfile,
}

#[derive(thiserror::Error, Debug)]
pub enum MinecraftAuthenticationError {
    #[error("Error reading public key during generation")]
    ReadingPublicKey,
    #[error("Failed to serialize private key to PEM: {0}")]
    PEMSerialize(#[from] p256::pkcs8::Error),
    #[error("Failed to serialize body to JSON during step {step:?}: {source}")]
    SerializeBody {
        step: MinecraftAuthStep,
        #[source]
        source: serde_json::Error,
    },
    #[error(
        "Failed to deserialize response to JSON during step {step:?}: {source}. Status Code: {status_code} Body: {raw}"
    )]
    DeserializeResponse {
        step: MinecraftAuthStep,
        raw: String,
        #[source]
        source: serde_json::Error,
        status_code: StatusCode,
    },
    #[error("Request failed during step {step:?}: {source}")]
    Request {
        step: MinecraftAuthStep,
        #[source]
        source: reqwest::Error,
    },
    #[error("Error reading XBOX Session ID header")]
    NoSessionId,
    #[error("Error reading user hash")]
    NoUserHash,
}

#[derive(Deserialize)]
struct OAuthErrorResponse {
    error: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XboxErrorResponse {
    xerr: u64,
}

impl MinecraftAuthenticationError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::DeserializeResponse {
                step: MinecraftAuthStep::RefreshOAuthToken,
                ..
            } => "minecraft_auth_token_expired",
            Self::DeserializeResponse {
                step: MinecraftAuthStep::SisuAuthenticate,
                ..
            } => "minecraft_auth_clock_out_of_sync",
            Self::DeserializeResponse {
                step: MinecraftAuthStep::MinecraftToken,
                status_code: StatusCode::TOO_MANY_REQUESTS,
                ..
            } => "minecraft_auth_rate_limited",
            Self::DeserializeResponse {
                step: MinecraftAuthStep::MinecraftToken,
                status_code,
                ..
            } if status_code.is_server_error() => {
                "minecraft_auth_service_unavailable"
            }
            Self::Request { source, .. } if source.is_request() => {
                let connection_refused = std::iter::successors(
                    Some(source as &(dyn std::error::Error + 'static)),
                    |&error| error.source(),
                )
                .any(|error| {
                    error.downcast_ref::<io::Error>().is_some_and(|error| {
                        error.kind() == io::ErrorKind::ConnectionRefused
                    })
                });

                if connection_refused {
                    "minecraft_auth_connection_refused"
                } else {
                    "minecraft_auth_network"
                }
            }
            Self::DeserializeResponse { step, raw, .. } => {
                match serde_json::from_str::<XboxErrorResponse>(raw)
                    .map(|response| response.xerr)
                {
                    Ok(2148916222) => "minecraft_auth_age_verification",
                    Ok(2148916227) => "minecraft_auth_banned",
                    Ok(2148916229) => "minecraft_auth_restricted",
                    Ok(2148916233) => "minecraft_auth_no_xbox_profile",
                    Ok(2148916234) => "minecraft_auth_terms_not_accepted",
                    Ok(2148916235) => "minecraft_auth_region_unavailable",
                    Ok(2148916236 | 2148916237) => {
                        "minecraft_auth_adult_verification"
                    }
                    Ok(2148916238) => "minecraft_auth_underage",
                    _ if matches!(step, MinecraftAuthStep::XstsAuthorize) => {
                        "minecraft_auth_xsts_rejected"
                    }
                    _ => "minecraft_auth_error",
                }
            }
            _ => "minecraft_auth_error",
        }
    }

    fn is_invalid_grant(&self) -> bool {
        matches!(
            self,
            Self::DeserializeResponse {
                step: MinecraftAuthStep::RefreshOAuthToken,
                raw,
                status_code: StatusCode::BAD_REQUEST,
                ..
            } if serde_json::from_str::<OAuthErrorResponse>(raw)
                .is_ok_and(|response| response.error == "invalid_grant")
        )
    }

    fn is_transient(&self) -> bool {
        match self {
            Self::Request { .. } => true,
            Self::DeserializeResponse { status_code, .. } => {
                *status_code == StatusCode::TOO_MANY_REQUESTS
                    || status_code.is_server_error()
            }
            _ => false,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MinecraftLoginFlow {
    pub verifier: String,
    pub challenge: String,
    pub session_id: String,
    pub auth_request_uri: String,
}

#[tracing::instrument]
pub async fn login_begin(
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<MinecraftLoginFlow> {
    let (pair, current_date) =
        DeviceTokenPair::refresh_and_get_device_token(Utc::now(), exec).await?;

    let verifier = generate_oauth_challenge();
    let result = sha2::Sha256::digest(&verifier);
    let challenge = BASE64_URL_SAFE_NO_PAD.encode(result);

    match sisu_authenticate(
        &pair.token.token,
        &challenge,
        &pair.key,
        current_date,
    )
    .await
    {
        Ok((session_id, redirect_uri)) => {
            return Ok(MinecraftLoginFlow {
                verifier,
                challenge,
                session_id,
                auth_request_uri: redirect_uri.value.msa_oauth_redirect,
            });
        }
        Err(err) => return Err(crate::ErrorKind::from(err).into()),
    }
}

#[tracing::instrument]
pub async fn login_finish(
    code: &str,
    flow: MinecraftLoginFlow,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<Credentials> {
    let (pair, _) =
        DeviceTokenPair::refresh_and_get_device_token(Utc::now(), exec).await?;

    let oauth_token = oauth_token(code, &flow.verifier).await?;
    let sisu_authorize = sisu_authorize(
        Some(&flow.session_id),
        &oauth_token.value.access_token,
        &pair.token.token,
        &pair.key,
        oauth_token.date,
    )
    .await?;

    let xbox_token = xsts_authorize(
        sisu_authorize.value,
        &pair.token.token,
        &pair.key,
        sisu_authorize.date,
    )
    .await?;
    let minecraft_token = minecraft_token(xbox_token.value).await?;

    minecraft_entitlements(&minecraft_token.access_token).await?;

    let mut credentials = Credentials {
        offline_profile: MinecraftProfile::default(),
        access_token: minecraft_token.access_token,
        refresh_token: oauth_token.value.refresh_token,
        expires: oauth_token.date
            + Duration::seconds(oauth_token.value.expires_in as i64),
        active: true,
    };

    // During login, we need to fetch the online profile at least once to get the
    // player UUID and name to use for the offline profile, in order for that offline
    // profile to make sense. It's also important to modify the returned credentials
    // object, as otherwise continued usage of it will skip the profile cache due to
    // the dummy UUID
    let online_profile = credentials
        .online_profile()
        .await
        .ok_or(io::Error::other("Failed to fetch player profile"))?;
    credentials.offline_profile = MinecraftProfile {
        id: online_profile.id,
        name: online_profile.name.clone(),
        ..credentials.offline_profile
    };

    credentials.upsert(exec).await?;

    Ok(credentials)
}

#[tracing::instrument]
pub async fn offline_auth(
    name: &str,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<Credentials> {
    let random_uuid = Uuid::new_v4();
    let access_token = "null".to_string();
    let refresh_token = "null".to_string();

    let mut credentials = Credentials {
        offline_profile: MinecraftProfile::default(),
        access_token,
        refresh_token,
        expires: Utc::now() + Duration::days(365 * 99),
        active: true,
    };

    credentials.offline_profile = MinecraftProfile {
        id: random_uuid,
        name: name.to_string(),
        ..credentials.offline_profile
    };

    credentials.upsert(exec).await?;

    Ok(credentials)
}

#[tracing::instrument]
pub async fn bedringh_auth(
    name: &str,
    token: Option<&str>,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<Credentials> {
    let name_trimmed = name.trim();
    let access_token = if let Some(t) = token {
        format!("bedringh_{t}")
    } else {
        "bedringh".to_string()
    };

    let existing_uuid = Credentials::get_all(exec)
        .await
        .ok()
        .and_then(|users| {
            users
                .iter()
                .find(|entry| {
                    let cred = entry.value();
                    cred.offline_profile.name.eq_ignore_ascii_case(name_trimmed)
                        && (cred.access_token == "bedringh"
                            || cred.access_token.starts_with("bedringh_")
                            || cred.refresh_token == "bedringh_refresh")
                })
                .map(|entry| *entry.key())
        });

    let jwt_uuid = token.and_then(|raw| {
        let t = raw.strip_prefix("bedringh_").unwrap_or(raw);
        let parts: Vec<&str> = t.split('.').collect();
        if parts.len() >= 2 {
            use base64::Engine;
            let payload_b64 = parts[1];
            let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(payload_b64)
                .or_else(|_| base64::engine::general_purpose::STANDARD.decode(payload_b64))
                .ok()?;
            let json: serde_json::Value = serde_json::from_slice(&decoded).ok()?;
            let id_str = json.get("id")?.as_str()?;
            Uuid::parse_str(id_str).ok()
        } else {
            None
        }
    });

    let uuid = jwt_uuid.unwrap_or_else(|| existing_uuid.unwrap_or_else(Uuid::new_v4));

    if let Some(old_uuid) = existing_uuid {
        if old_uuid != uuid {
            let _ = Credentials::remove(old_uuid, exec).await;
        }
    }

    let refresh_token = "bedringh_refresh".to_string();

    let mut credentials = Credentials {
        offline_profile: MinecraftProfile::default(),
        access_token,
        refresh_token,
        expires: Utc::now() + Duration::days(365 * 99),
        active: true,
    };

    credentials.offline_profile = MinecraftProfile {
        id: uuid,
        name: name_trimmed.to_string(),
        ..credentials.offline_profile
    };

    credentials.upsert(exec).await?;

    Ok(credentials)
}

#[tracing::instrument]
pub async fn klauncher_auth(
    name: &str,
    password: Option<&str>,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<Credentials> {
    let name_trimmed = name.trim();
    let access_token = if let Some(pass) = password {
        let client = &*INSECURE_REQWEST_CLIENT;
        let resp = client
            .post("https://api.klaun.ch/v2/user/auth/login")
            .json(&serde_json::json!({
                "login": name_trimmed,
                "password": pass,
            }))
            .send()
            .await;

        match resp {
            Ok(res) if res.status().is_success() => {
                if let Ok(json) = res.json::<serde_json::Value>().await {
                    let token_opt = json.get("data")
                        .and_then(|d| d.get("access_token").or_else(|| d.get("token")))
                        .or_else(|| json.get("access_token"))
                        .or_else(|| json.get("token"))
                        .and_then(|t| t.as_str());

                    if let Some(token) = token_opt {
                        format!("kl_{}", token)
                    } else {
                        "kl".to_string()
                    }
                } else {
                    "kl".to_string()
                }
            }
            Ok(res) if res.status().as_u16() == 401 => {
                let err_msg = if let Ok(json) = res.json::<serde_json::Value>().await {
                    json.get("message").and_then(|m| m.as_str()).unwrap_or("Неверный логин или пароль KLauncher").to_string()
                } else {
                    "Неверный логин или пароль KLauncher".to_string()
                };
                return Err(crate::ErrorKind::OtherError(err_msg).as_error());
            }
            _ => "kl".to_string(),
        }
    } else {
        "kl".to_string()
    };

    let existing_uuid = Credentials::get_all(exec)
        .await
        .ok()
        .and_then(|users| {
            users
                .iter()
                .find(|entry| {
                    let cred = entry.value();
                    cred.offline_profile.name.eq_ignore_ascii_case(name_trimmed)
                        && (cred.access_token == "kl"
                            || cred.access_token.starts_with("kl_")
                            || cred.refresh_token == "kl_refresh")
                })
                .map(|entry| *entry.key())
        });

    let uuid = existing_uuid.unwrap_or_else(Uuid::new_v4);
    let refresh_token = "kl_refresh".to_string();

    let mut credentials = Credentials {
        offline_profile: MinecraftProfile::default(),
        access_token: access_token.clone(),
        refresh_token,
        expires: Utc::now() + Duration::days(365 * 99),
        active: true,
    };

    credentials.offline_profile = MinecraftProfile {
        id: uuid,
        name: name_trimmed.to_string(),
        ..credentials.offline_profile
    };

    credentials.upsert(exec).await?;

    // Если есть токен авторизации KLauncher — сразу синхронизируем все скины с аккаунта
    if let Some(kl_token) = credentials.access_token.strip_prefix("kl_").filter(|t| !t.is_empty()) {
        if let Ok(state) = crate::State::get().await {
            if let Ok(stream) = crate::state::minecraft_skins::CustomMinecraftSkin::get_all(uuid, &state.pool).await {
                use futures_lite::StreamExt;
                let mut saved_custom_skins = stream.collect::<Vec<_>>().await;
                let _ = crate::api::minecraft_skins::sync_klauncher_owned_skins(
                    uuid,
                    kl_token,
                    &mut saved_custom_skins,
                    &state.pool,
                )
                .await;
            }
        }
    }

    // Загружаем скин — если есть токен, используем авторизованный запрос
    let client = &*INSECURE_REQWEST_CLIENT;
    let skin_request = if access_token.starts_with("kl_") {
        let token = &access_token["kl_".len()..];
        client
            .get(format!("https://api.klaun.ch/v2/user/skin?nick={}", name_trimmed))
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await
    } else {
        client
            .get(format!("https://api.klaun.ch/v2/user/skin?nick={}", name_trimmed))
            .send()
            .await
    };

    let mut downloaded_bytes: Option<bytes::Bytes> = None;

    if let Ok(resp) = skin_request {
        if resp.status().is_success() {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(skin_url) = json
                    .get("textures")
                    .and_then(|t| t.get("SKIN"))
                    .and_then(|s| s.get("url"))
                    .and_then(|u| u.as_str())
                {
                    let https_url = skin_url.replace("http://", "https://");
                    if let Ok(bytes_resp) = client.get(&https_url).send().await {
                        if let Ok(bytes) = bytes_resp.bytes().await {
                            downloaded_bytes = Some(bytes);
                        }
                    }
                }
            }
        }
    }

    // Если сервер KLauncher недоступен (500/502/504) или скин не найден, пробуем fallback
    if downloaded_bytes.is_none() {
        if let Ok(bytes_resp) = client.get(format!("https://mc-heads.net/skin/{}", name_trimmed)).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    if let Some(bytes) = downloaded_bytes {
        let texture_key = format!("{:x}", sha2::Sha256::digest(&bytes));
        if let Ok(state) = crate::State::get().await {
            let mut has_skins = false;
            if let Ok(stream) = crate::state::minecraft_skins::CustomMinecraftSkin::get_all(uuid, &state.pool).await {
                use futures_lite::StreamExt;
                if stream.collect::<Vec<_>>().await.len() > 0 {
                    has_skins = true;
                }
            }

            if !has_skins {
                let _ = crate::state::minecraft_skins::CustomMinecraftSkin::add(
                    uuid,
                    &texture_key,
                    &bytes,
                    MinecraftSkinVariant::Classic,
                    None,
                    crate::state::minecraft_skins::CustomMinecraftSkinInsertPosition::Top,
                    &state.pool,
                )
                .await;
            }
        }
    }

    Ok(credentials)
}

#[tracing::instrument]
pub async fn tlauncher_auth(
    name: &str,
    password: Option<&str>,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<Credentials> {
    let name_trimmed = name.trim();
    let mut resolved_uuid: Option<Uuid> = None;
    let mut resolved_display_name = name_trimmed.to_string();
    let mut resolved_skin_url: Option<String> = None;

    let access_token = if let Some(pass) = password {
        let client = &*INSECURE_REQWEST_CLIENT;
        let client_token = Uuid::new_v4().to_string();

        let req_body = serde_json::json!({
            "agent": {
                "name": "Minecraft",
                "version": 1
            },
            "username": name_trimmed,
            "password": pass,
            "clientToken": client_token,
            "requestUser": true
        });

        // Try primary auth server (skins.tl.vg is reachable in RU), then fallback mirror
        let primary_url = "http://skins.tl.vg/skin/authentication/authenticate";
        let mirror_url = "https://auth.tlauncher.org/skin/authentication/authenticate";

        let mut resp = client
            .post(primary_url)
            .header("User-Agent", "TLauncher/2.9374")
            .json(&req_body)
            .send()
            .await;

        if resp.is_err() {
            resp = client
                .post(mirror_url)
                .header("User-Agent", "TLauncher/2.9374")
                .json(&req_body)
                .send()
                .await;
        }

        match resp {
            Ok(res) if res.status().is_success() => {
                if let Ok(json) = res.json::<serde_json::Value>().await {
                    let token_opt = json.get("accessToken").and_then(|t| t.as_str());

                    if let Some(profile) = json.get("selectedProfile") {
                        if let Some(p_name) = profile.get("name").and_then(|n| n.as_str()) {
                            resolved_display_name = p_name.to_string();
                        }
                        if let Some(p_id) = profile.get("id").and_then(|i| i.as_str()) {
                            if let Ok(u) = Uuid::parse_str(p_id) {
                                resolved_uuid = Some(u);
                            } else if p_id.len() == 32 {
                                let hyphenated = format!(
                                    "{}-{}-{}-{}-{}",
                                    &p_id[0..8],
                                    &p_id[8..12],
                                    &p_id[12..16],
                                    &p_id[16..20],
                                    &p_id[20..32]
                                );
                                if let Ok(u) = Uuid::parse_str(&hyphenated) {
                                    resolved_uuid = Some(u);
                                }
                            }
                        }

                        // Извлекаем URL скина из properties (base64-encoded JSON текстуры)
                        if let Some(props) = profile.get("properties").and_then(|p| p.as_array()) {
                            for prop in props {
                                if prop.get("name").and_then(|n| n.as_str()) == Some("textures") {
                                    if let Some(b64_val) = prop.get("value").and_then(|v| v.as_str()) {
                                        use base64::Engine;
                                        if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(b64_val) {
                                            if let Ok(tex_json) = serde_json::from_slice::<serde_json::Value>(&decoded) {
                                                if let Some(skin_url) = tex_json
                                                    .get("textures")
                                                    .and_then(|t| t.get("SKIN"))
                                                    .and_then(|s| s.get("url"))
                                                    .and_then(|u| u.as_str())
                                                {
                                                    resolved_skin_url = Some(skin_url.to_string());
                                                }
                                            }
                                        }
                                    }
                                    break;
                                }
                            }
                        }
                    }

                    if let Some(token) = token_opt {
                        format!("tl_{}", token)
                    } else {
                        "tl".to_string()
                    }
                } else {
                    "tl".to_string()
                }
            }
            Ok(res) if res.status().as_u16() == 403 => {
                let err_msg = if let Ok(json) = res.json::<serde_json::Value>().await {
                    json.get("errorMessage")
                        .or_else(|| json.get("error"))
                        .and_then(|m| m.as_str())
                        .unwrap_or("Неверный логин или пароль TLauncher")
                        .to_string()
                } else {
                    "Неверный логин или пароль TLauncher".to_string()
                };
                return Err(crate::ErrorKind::OtherError(err_msg).as_error());
            }
            Ok(res) => {
                let status = res.status();
                let err_msg = if let Ok(json) = res.json::<serde_json::Value>().await {
                    json.get("errorMessage")
                        .or_else(|| json.get("error"))
                        .and_then(|m| m.as_str())
                        .unwrap_or(&format!("Ошибка сервера авторизации TLauncher ({status})"))
                        .to_string()
                } else {
                    format!("Ошибка сервера авторизации TLauncher ({status})")
                };
                return Err(crate::ErrorKind::OtherError(err_msg).as_error());
            }
            Err(e) => {
                return Err(crate::ErrorKind::OtherError(format!(
                    "Не удалось связаться с сервером авторизации TLauncher: {e}"
                ))
                .as_error());
            }
        }
    } else {
        "tl".to_string()
    };

    let existing_uuid = Credentials::get_all(exec)
        .await
        .ok()
        .and_then(|users| {
            users
                .iter()
                .find(|entry| {
                    let cred = entry.value();
                    cred.offline_profile.name.eq_ignore_ascii_case(name_trimmed)
                        && (cred.access_token == "tl"
                            || cred.access_token.starts_with("tl_")
                            || cred.refresh_token == "tl_refresh")
                })
                .map(|entry| *entry.key())
        });

    let uuid = resolved_uuid
        .or(existing_uuid)
        .unwrap_or_else(Uuid::new_v4);
    let refresh_token = "tl_refresh".to_string();

    let mut credentials = Credentials {
        offline_profile: MinecraftProfile::default(),
        access_token: access_token.clone(),
        refresh_token,
        expires: Utc::now() + Duration::days(365 * 99),
        active: true,
    };

    credentials.offline_profile = MinecraftProfile {
        id: uuid,
        name: resolved_display_name,
        ..credentials.offline_profile
    };

    credentials.upsert(exec).await?;

    // Попытка загрузить скин игрока из сервиса скинов TLauncher или mc-heads
    let client = &*INSECURE_REQWEST_CLIENT;
    let mut downloaded_bytes: Option<bytes::Bytes> = None;

    // 1. Если при авторизации получили URL скина из properties/textures — используем его первым
    if let Some(ref skin_direct_url) = resolved_skin_url {
        let direct_url = skin_direct_url
            .replace("https://auth.tlauncher.org", "http://skins.tl.vg")
            .replace("http://auth.tlauncher.org", "http://skins.tl.vg")
            .replace("https://auth.tlauncher.ru", "http://skins.tl.vg")
            .replace("http://auth.tlauncher.ru", "http://skins.tl.vg");
        if let Ok(bytes_resp) = client.get(&direct_url).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    // 2. Пробуем TLauncher skin profile API через рабочий skins.tl.vg
    if downloaded_bytes.is_none() {
        let profile_url = format!("http://skins.tl.vg/skin/profile/texture/login/{}", name_trimmed);
        if let Ok(resp) = client
            .get(&profile_url)
            .header("User-Agent", "TLauncher/2.9374")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    let raw_skin_opt = json
                        .get("SKIN")
                        .and_then(|s| s.get("url"))
                        .and_then(|u| u.as_str())
                        .or_else(|| json.get("skinUrl").and_then(|u| u.as_str()))
                        .or_else(|| {
                            json.get("textures")
                                .and_then(|t| t.get("SKIN"))
                                .and_then(|s| s.get("url"))
                                .and_then(|u| u.as_str())
                        });
                    if let Some(raw_skin) = raw_skin_opt {
                        let direct_url = raw_skin
                            .replace("https://auth.tlauncher.org", "http://skins.tl.vg")
                            .replace("http://auth.tlauncher.org", "http://skins.tl.vg")
                            .replace("https://auth.tlauncher.ru", "http://skins.tl.vg")
                            .replace("http://auth.tlauncher.ru", "http://skins.tl.vg");
                        if let Ok(bytes_resp) = client.get(&direct_url).send().await {
                            if bytes_resp.status().is_success() {
                                if let Ok(bytes) = bytes_resp.bytes().await {
                                    if !bytes.is_empty() {
                                        downloaded_bytes = Some(bytes);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Прямой fallback по формату TLauncher: http://skins.tl.vg/skin/fileservice/skins/skin_{name}.png
    if downloaded_bytes.is_none() {
        let direct_file_url = format!("http://skins.tl.vg/skin/fileservice/skins/skin_{}.png", name_trimmed);
        if let Ok(bytes_resp) = client.get(&direct_file_url).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    // 4. Fallback на mc-heads.net, только если скин на TLauncher не найден
    if downloaded_bytes.is_none() {
        if let Ok(bytes_resp) = client.get(format!("https://mc-heads.net/skin/{}", name_trimmed)).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    if let Some(bytes) = downloaded_bytes {
        let texture_key = format!("{:x}", sha2::Sha256::digest(&bytes));
        if let Ok(state) = crate::State::get().await {
            let _ = crate::state::minecraft_skins::CustomMinecraftSkin::add(
                uuid,
                &texture_key,
                &bytes,
                MinecraftSkinVariant::Classic,
                None,
                crate::state::minecraft_skins::CustomMinecraftSkinInsertPosition::Top,
                &state.pool,
            )
            .await;
        }
    }

    Ok(credentials)
}

#[tracing::instrument]
pub async fn elyby_auth(
    name: &str,
    password: Option<&str>,
    two_factor: Option<&str>,
    exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
) -> crate::Result<Credentials> {
    let name_trimmed = name.trim();
    let mut resolved_uuid: Option<Uuid> = None;
    let mut resolved_display_name = name_trimmed.to_string();
    let mut resolved_skin_url: Option<String> = None;

    let access_token = if let Some(pass) = password {
        let client = &*INSECURE_REQWEST_CLIENT;
        let client_token = Uuid::new_v4().to_string();

        let final_password = match two_factor.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(tf) => format!("{}:{}", pass, tf),
            None => pass.to_string(),
        };

        let req_body = serde_json::json!({
            "agent": {
                "name": "Minecraft",
                "version": 1
            },
            "username": name_trimmed,
            "password": final_password,
            "clientToken": client_token,
            "requestUser": true
        });

        let url = "https://authserver.ely.by/auth/authenticate";
        let resp = client
            .post(url)
            .header("User-Agent", "BedringhLauncher/1.0")
            .json(&req_body)
            .send()
            .await;

        match resp {
            Ok(res) if res.status().is_success() => {
                if let Ok(json) = res.json::<serde_json::Value>().await {
                    let token_opt = json.get("accessToken").and_then(|t| t.as_str());

                    if let Some(profile) = json.get("selectedProfile") {
                        if let Some(p_name) = profile.get("name").and_then(|n| n.as_str()) {
                            resolved_display_name = p_name.to_string();
                        }
                        if let Some(p_id) = profile.get("id").and_then(|i| i.as_str()) {
                            if let Ok(u) = Uuid::parse_str(p_id) {
                                resolved_uuid = Some(u);
                            } else if p_id.len() == 32 {
                                let hyphenated = format!(
                                    "{}-{}-{}-{}-{}",
                                    &p_id[0..8],
                                    &p_id[8..12],
                                    &p_id[12..16],
                                    &p_id[16..20],
                                    &p_id[20..32]
                                );
                                if let Ok(u) = Uuid::parse_str(&hyphenated) {
                                    resolved_uuid = Some(u);
                                }
                            }
                        }

                        // Извлекаем URL скина из properties (base64-encoded JSON)
                        if let Some(props) = profile.get("properties").and_then(|p| p.as_array()) {
                            for prop in props {
                                if prop.get("name").and_then(|n| n.as_str()) == Some("textures") {
                                    if let Some(b64_val) = prop.get("value").and_then(|v| v.as_str()) {
                                        use base64::Engine;
                                        if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(b64_val) {
                                            if let Ok(tex_json) = serde_json::from_slice::<serde_json::Value>(&decoded) {
                                                if let Some(skin_url) = tex_json
                                                    .get("textures")
                                                    .and_then(|t| t.get("SKIN"))
                                                    .and_then(|s| s.get("url"))
                                                    .and_then(|u| u.as_str())
                                                {
                                                    resolved_skin_url = Some(skin_url.to_string());
                                                }
                                            }
                                        }
                                    }
                                    break;
                                }
                            }
                        }
                    }

                    if let Some(token) = token_opt {
                        format!("elyby_{}", token)
                    } else {
                        "elyby".to_string()
                    }
                } else {
                    "elyby".to_string()
                }
            }
            Ok(res) if res.status().as_u16() == 401 || res.status().as_u16() == 403 => {
                let err_msg = if let Ok(json) = res.json::<serde_json::Value>().await {
                    json.get("errorMessage")
                        .or_else(|| json.get("error"))
                        .and_then(|m| m.as_str())
                        .unwrap_or("Неверный логин или пароль Ely.by")
                        .to_string()
                } else {
                    "Неверный логин или пароль Ely.by".to_string()
                };
                return Err(crate::ErrorKind::OtherError(err_msg).as_error());
            }
            Ok(res) => {
                let status = res.status();
                let err_msg = if let Ok(json) = res.json::<serde_json::Value>().await {
                    json.get("errorMessage")
                        .or_else(|| json.get("error"))
                        .and_then(|m| m.as_str())
                        .unwrap_or(&format!("Ошибка сервера авторизации Ely.by ({status})"))
                        .to_string()
                } else {
                    format!("Ошибка сервера авторизации Ely.by ({status})")
                };
                return Err(crate::ErrorKind::OtherError(err_msg).as_error());
            }
            Err(e) => {
                return Err(crate::ErrorKind::OtherError(format!(
                    "Не удалось связаться с сервером авторизации Ely.by: {e}"
                ))
                .as_error());
            }
        }
    } else {
        "elyby".to_string()
    };

    let existing_uuid = Credentials::get_all(exec)
        .await
        .ok()
        .and_then(|users| {
            users
                .iter()
                .find(|entry| {
                    let cred = entry.value();
                    cred.offline_profile.name.eq_ignore_ascii_case(name_trimmed)
                        && (cred.access_token == "elyby"
                            || cred.access_token.starts_with("elyby_")
                            || cred.refresh_token == "elyby_refresh")
                })
                .map(|entry| *entry.key())
        });

    let uuid = resolved_uuid
        .or(existing_uuid)
        .unwrap_or_else(Uuid::new_v4);
    let refresh_token = "elyby_refresh".to_string();

    let mut credentials = Credentials {
        offline_profile: MinecraftProfile::default(),
        access_token: access_token.clone(),
        refresh_token,
        expires: Utc::now() + Duration::days(365 * 99),
        active: true,
    };

    credentials.offline_profile = MinecraftProfile {
        id: uuid,
        name: resolved_display_name,
        ..credentials.offline_profile
    };

    credentials.upsert(exec).await?;

    // Загрузка скина игрока из Ely.by
    let client = &*INSECURE_REQWEST_CLIENT;
    let mut downloaded_bytes: Option<bytes::Bytes> = None;

    // 1. По URL из properties/textures (если был авторизованный запрос)
    if let Some(ref skin_direct_url) = resolved_skin_url {
        if let Ok(bytes_resp) = client.get(skin_direct_url).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    // 2. Ely.by skin profile API: http://skinsystem.ely.by/textures/{name}
    if downloaded_bytes.is_none() {
        let profile_url = format!("http://skinsystem.ely.by/textures/{}", name_trimmed);
        if let Ok(resp) = client.get(&profile_url).send().await {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(skin_url) = json
                        .get("SKIN")
                        .and_then(|s| s.get("url"))
                        .and_then(|u| u.as_str())
                    {
                        if let Ok(bytes_resp) = client.get(skin_url).send().await {
                            if bytes_resp.status().is_success() {
                                if let Ok(bytes) = bytes_resp.bytes().await {
                                    if !bytes.is_empty() {
                                        downloaded_bytes = Some(bytes);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Fallback на прямое скачивание http://skinsystem.ely.by/textures/skins/{name}.png
    if downloaded_bytes.is_none() {
        let direct_url = format!("http://skinsystem.ely.by/textures/skins/{}.png", name_trimmed);
        if let Ok(bytes_resp) = client.get(&direct_url).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    // 4. Fallback на mc-heads.net
    if downloaded_bytes.is_none() {
        if let Ok(bytes_resp) = client.get(format!("https://mc-heads.net/skin/{}", name_trimmed)).send().await {
            if bytes_resp.status().is_success() {
                if let Ok(bytes) = bytes_resp.bytes().await {
                    if !bytes.is_empty() {
                        downloaded_bytes = Some(bytes);
                    }
                }
            }
        }
    }

    if let Some(bytes) = downloaded_bytes {
        let texture_key = format!("{:x}", sha2::Sha256::digest(&bytes));
        if let Ok(state) = crate::State::get().await {
            let _ = crate::state::minecraft_skins::CustomMinecraftSkin::add(
                uuid,
                &texture_key,
                &bytes,
                MinecraftSkinVariant::Classic,
                None,
                crate::state::minecraft_skins::CustomMinecraftSkinInsertPosition::Top,
                &state.pool,
            )
            .await;
        }
    }

    Ok(credentials)
}

#[derive(Deserialize, Debug, Clone)]
pub struct Credentials {
    /// The offline profile of the user these credentials are for.
    ///
    /// Such a profile can only be relied upon to have a proper player UUID, which is
    /// never changed. A potentially stale username may be available, but no other data
    /// such as skins or capes is available.
    #[serde(rename = "profile")]
    pub offline_profile: MinecraftProfile,
    pub access_token: String,
    pub refresh_token: String,
    pub expires: DateTime<Utc>,
    pub active: bool,
}

/// An entry in the player profile cache, keyed by player UUID.
pub(super) enum ProfileCacheEntry {
    /// A cached profile that is valid, even though it may be stale.
    Hit(Arc<MinecraftProfile>),
    /// A negative profile fetch result due to an authentication error,
    /// from which we're recovering by holding off from repeatedly
    /// attempting to fetch the profile until the token is refreshed
    /// or some time has passed.
    AuthErrorBackoff {
        likely_expired_token: String,
        last_attempt: Instant,
    },
}

/// A thread-safe cache of online profiles, used to avoid fetching the
/// same profile multiple times as long as they don't get too stale.
///
/// The cache has to be static because credential objects are short lived
/// and disposable, and in the future several threads may be interested in
/// profile data.
pub(super) static PROFILE_CACHE: Mutex<
    HashMap<Uuid, ProfileCacheEntry, BuildHasherDefault<DefaultHasher>>,
> = Mutex::const_new(HashMap::with_hasher(BuildHasherDefault::new()));

const ONLINE_PROFILE_CACHE_MAX_AGE: std::time::Duration =
    std::time::Duration::from_secs(60);
const ONLINE_PROFILE_LIVE_STATE_MAX_AGE: std::time::Duration =
    std::time::Duration::from_secs(5);
const ONLINE_PROFILE_AUTH_ERROR_BACKOFF: std::time::Duration =
    std::time::Duration::from_secs(60);

#[derive(Debug, Clone, Copy)]
enum OnlineProfileCacheIntent {
    NormalRead,
    LiveStateRead,
    RefreshFromMojang,
}

impl OnlineProfileCacheIntent {
    fn max_age(self) -> std::time::Duration {
        match self {
            Self::NormalRead => ONLINE_PROFILE_CACHE_MAX_AGE,
            Self::LiveStateRead => ONLINE_PROFILE_LIVE_STATE_MAX_AGE,
            Self::RefreshFromMojang => std::time::Duration::ZERO,
        }
    }

    fn can_use_stale_on_fetch_error(self) -> bool {
        matches!(self, Self::LiveStateRead)
    }
}

struct RefreshedTokens {
    access_token: String,
    refresh_token: String,
    expires: DateTime<Utc>,
}

#[derive(Default)]
struct RefreshState {
    tokens: Option<RefreshedTokens>,
    transient_failure_at: Option<Instant>,
}

static REFRESH_STATES: Mutex<
    HashMap<Uuid, Arc<Mutex<RefreshState>>, BuildHasherDefault<DefaultHasher>>,
> = Mutex::const_new(HashMap::with_hasher(BuildHasherDefault::new()));

const REFRESH_TRANSIENT_FAILURE_BACKOFF: std::time::Duration =
    std::time::Duration::from_secs(30);

/// Whether a token expiring at `expires` should be refreshed now.
///
/// Uses a margin of 5 minutes to give e.g. Minecraft and potentially other
/// operations that depend on a fresh token 5 minutes to complete from now,
/// and deal with some classes of clock skew.
fn needs_refresh(expires: DateTime<Utc>) -> bool {
    expires <= Utc::now() + Duration::minutes(5)
}

impl Credentials {
    /// Refreshes the authentication tokens for this user if they are expired, or
    /// very close to expiration.
    async fn refresh(
        &mut self,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<()> {
        if !needs_refresh(self.expires) {
            return Ok(());
        }

        let state = Arc::clone(
            REFRESH_STATES
                .lock()
                .await
                .entry(self.offline_profile.id)
                .or_default(),
        );
        let mut state = state.lock().await;

        if let Some(tokens) = &state.tokens
            && !needs_refresh(tokens.expires)
        {
            self.access_token.clone_from(&tokens.access_token);
            self.refresh_token.clone_from(&tokens.refresh_token);
            self.expires = tokens.expires;
            return Ok(());
        }

        if state.transient_failure_at.is_some_and(|failed_at| {
            failed_at.elapsed() < REFRESH_TRANSIENT_FAILURE_BACKOFF
        }) {
            return Ok(());
        }

        match self.refresh_tokens(exec).await {
            Ok(()) => {
                state.tokens = Some(RefreshedTokens {
                    access_token: self.access_token.clone(),
                    refresh_token: self.refresh_token.clone(),
                    expires: self.expires,
                });
                state.transient_failure_at = None;
                Ok(())
            }
            Err(err) => {
                if matches!(
                    &*err.raw,
                    ErrorKind::MinecraftAuthenticationError(source)
                        if source.is_transient()
                ) {
                    state.transient_failure_at = Some(Instant::now());
                }
                Err(err)
            }
        }
    }

    async fn refresh_tokens(
        &mut self,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<()> {
        let oauth_token = oauth_refresh(&self.refresh_token).await?;
        let (pair, current_date) =
            DeviceTokenPair::refresh_and_get_device_token(
                oauth_token.date,
                exec,
            )
            .await?;

        let sisu_authorize = sisu_authorize(
            None,
            &oauth_token.value.access_token,
            &pair.token.token,
            &pair.key,
            current_date,
        )
        .await?;

        let xbox_token = xsts_authorize(
            sisu_authorize.value,
            &pair.token.token,
            &pair.key,
            sisu_authorize.date,
        )
        .await?;

        let minecraft_token = minecraft_token(xbox_token.value).await?;

        self.access_token = minecraft_token.access_token;
        self.refresh_token = oauth_token.value.refresh_token;
        self.expires = oauth_token.date
            + Duration::seconds(oauth_token.value.expires_in as i64);

        self.upsert(exec).await?;

        Ok(())
    }

    /// Returns online profile data when the cached copy is still recent enough.
    #[tracing::instrument(skip(self))]
    pub async fn online_profile(&self) -> Option<Arc<MinecraftProfile>> {
        self.online_profile_with_cache_intent(
            OnlineProfileCacheIntent::NormalRead,
        )
        .await
    }

    /// Returns profile data recent enough for skin and cape state.
    ///
    /// Reuses a profile read from the last few seconds so opening the skins page
    /// does not send several identical Mojang requests.
    #[tracing::instrument(skip(self))]
    pub async fn online_profile_fresh(&self) -> Option<Arc<MinecraftProfile>> {
        self.online_profile_with_cache_intent(
            OnlineProfileCacheIntent::LiveStateRead,
        )
        .await
    }

    /// Fetches the online profile from Mojang after a skin or cape change.
    #[tracing::instrument(skip(self))]
    pub async fn refresh_online_profile(
        &self,
    ) -> Option<Arc<MinecraftProfile>> {
        self.online_profile_with_cache_intent(
            OnlineProfileCacheIntent::RefreshFromMojang,
        )
        .await
    }

    async fn online_profile_with_cache_intent(
        &self,
        cache_intent: OnlineProfileCacheIntent,
    ) -> Option<Arc<MinecraftProfile>> {
        // Offline, KLauncher, TLauncher, Ely.by, and Bedringh accounts do not have Mojang profiles.
        if self.access_token == "null"
            || self.access_token == "kl"
            || self.access_token.starts_with("kl")
            || self.refresh_token == "kl_refresh"
            || self.access_token == "tl"
            || self.access_token.starts_with("tl")
            || self.refresh_token == "tl_refresh"
            || self.access_token == "elyby"
            || self.access_token.starts_with("elyby")
            || self.access_token == "bedringh"
            || self.access_token.starts_with("bedringh")
        {
            return None;
        }

        let max_age = cache_intent.max_age();
        let stale_profile = {
            let mut profile_cache = PROFILE_CACHE.lock().await;
            let mut remove_cached_entry = false;

            let stale_profile = if let Some(cache_entry) =
                profile_cache.get(&self.offline_profile.id)
            {
                match cache_entry {
                    ProfileCacheEntry::Hit(profile)
                        if profile.is_fresh(max_age) =>
                    {
                        return Some(Arc::clone(profile));
                    }
                    ProfileCacheEntry::Hit(profile) => {
                        Some(Arc::clone(profile))
                    }
                    // Auth errors must be handled with a backoff strategy because it
                    // has been experimentally found that Mojang quickly rate limits
                    // the profile data endpoint on repeated attempts with bad auth
                    ProfileCacheEntry::AuthErrorBackoff {
                        likely_expired_token,
                        last_attempt,
                    } if &self.access_token != likely_expired_token
                        || Instant::now()
                            .saturating_duration_since(*last_attempt)
                            > ONLINE_PROFILE_AUTH_ERROR_BACKOFF =>
                    {
                        remove_cached_entry = true;
                        None
                    }
                    ProfileCacheEntry::AuthErrorBackoff { .. } => {
                        return None;
                    }
                }
            } else {
                None
            };

            if remove_cached_entry {
                profile_cache.remove(&self.offline_profile.id);
            }

            stale_profile
        };

        match minecraft_profile(&self.access_token).await {
            Ok(profile) => {
                let profile = Arc::new(profile);
                let cache_entry = ProfileCacheEntry::Hit(Arc::clone(&profile));

                let mut profile_cache = PROFILE_CACHE.lock().await;
                if self.offline_profile.id != profile.id {
                    profile_cache.remove(&self.offline_profile.id);
                }
                profile_cache.insert(profile.id, cache_entry);

                Some(profile)
            }
            Err(
                err @ MinecraftAuthenticationError::DeserializeResponse {
                    status_code: StatusCode::UNAUTHORIZED,
                    ..
                },
            ) => {
                tracing::warn!(
                    "Failed to fetch online profile for UUID {} likely due to stale credentials, backing off: {err}",
                    self.offline_profile.id
                );

                let mut profile_cache = PROFILE_CACHE.lock().await;
                profile_cache.insert(
                    self.offline_profile.id,
                    ProfileCacheEntry::AuthErrorBackoff {
                        likely_expired_token: self.access_token.clone(),
                        last_attempt: Instant::now(),
                    },
                );

                None
            }
            Err(err) => {
                tracing::warn!(
                    "Failed to fetch online profile for UUID {}: {err}",
                    self.offline_profile.id
                );

                if cache_intent.can_use_stale_on_fetch_error() {
                    stale_profile
                } else {
                    None
                }
            }
        }
    }

    /// Attempts to fetch the online profile for this user if possible, and if that fails
    /// falls back to the known offline profile data.
    ///
    /// See also the [`online_profile`](Self::online_profile) method.
    pub async fn maybe_online_profile(
        &self,
    ) -> MaybeOnlineMinecraftProfile<'_> {
        let online_profile = self.online_profile().await;
        online_profile.map_or_else(
            || MaybeOnlineMinecraftProfile::Offline(&self.offline_profile),
            MaybeOnlineMinecraftProfile::Online,
        )
    }

    /// Like [`get_active`](Self::get_active), but enforces credentials to be
    /// successfully refreshed unless the failure is transient, such as the
    /// network being unreachable or Mojang rate limiting the refresh.
    #[tracing::instrument]
    pub async fn get_default_credential(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<Option<Credentials>> {
        let credentials = Self::get_active(exec).await?;

        if let Some(mut creds) = credentials {
            let res = creds.refresh(exec).await;

            match res {
                Ok(_) => Ok(Some(creds)),
                Err(err) => {
                    if matches!(
                        &*err.raw,
                        ErrorKind::MinecraftAuthenticationError(source)
                            if source.is_transient()
                    ) {
                        return Ok(Some(creds));
                    }

                    if matches!(
                        &*err.raw,
                        ErrorKind::MinecraftAuthenticationError(source)
                            if source.is_invalid_grant()
                    ) {
                        Self::remove(creds.offline_profile.id, exec).await?;

                        if let Some((_, mut user)) =
                            Self::get_all(exec).await?.into_iter().next()
                        {
                            user.active = true;
                            user.upsert(exec).await?;
                        }

                        return Ok(None);
                    }

                    Err(err)
                }
            }
        } else {
            Ok(None)
        }
    }

    /// Fetches the currently selected credentials from the database without
    /// refreshing them.
    pub async fn get_active(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<Option<Self>> {
        let res = sqlx::query!(
            "
            SELECT
                uuid, active, username, access_token, refresh_token, expires
            FROM minecraft_users
            WHERE active = TRUE
            "
        )
        .fetch_optional(exec)
        .await?;

        Ok(match res {
            Some(x) => {
                let credentials = Self {
                    offline_profile: MinecraftProfile {
                        id: Uuid::parse_str(&x.uuid).unwrap_or_default(),
                        name: x.username,
                        ..MinecraftProfile::default()
                    },
                    access_token: x.access_token,
                    refresh_token: x.refresh_token,
                    expires: Utc
                        .timestamp_opt(x.expires, 0)
                        .single()
                        .unwrap_or_else(Utc::now),
                    active: x.active == 1,
                };
                Some(credentials)
            }
            None => None,
        })
    }

    pub async fn get_all(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<DashMap<Uuid, Self>> {
        let res = sqlx::query!(
            "
            SELECT
                uuid, active, username, access_token, refresh_token, expires
            FROM minecraft_users
            "
        )
        .fetch(exec)
        .try_fold(DashMap::new(), |acc, x| {
            let uuid = Uuid::parse_str(&x.uuid).unwrap_or_default();
            let mut credentials = Self {
                offline_profile: MinecraftProfile {
                    id: uuid,
                    name: x.username,
                    ..MinecraftProfile::default()
                },
                access_token: x.access_token,
                refresh_token: x.refresh_token,
                expires: Utc
                    .timestamp_opt(x.expires, 0)
                    .single()
                    .unwrap_or_else(Utc::now),
                active: x.active == 1,
            };

            async move {
                credentials.refresh(exec).await.ok();
                acc.insert(uuid, credentials);

                Ok(acc)
            }
        })
        .await?;

        Ok(res)
    }

    pub async fn upsert(
        &self,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<()> {
        let profile = self.maybe_online_profile().await;
        let expires = self.expires.timestamp();
        let uuid = profile.id.as_hyphenated().to_string();

        if self.active {
            sqlx::query!(
                "
                UPDATE minecraft_users
                SET active = FALSE
                ",
            )
            .execute(exec)
            .await?;
        }

        sqlx::query!(
            "
            INSERT INTO minecraft_users (uuid, active, username, access_token, refresh_token, expires)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (uuid) DO UPDATE SET
                active = $2,
                username = $3,
                access_token = $4,
                refresh_token = $5,
                expires = $6
            ",
            uuid,
            self.active,
            profile.name,
            self.access_token,
            self.refresh_token,
            expires,
        )
            .execute(exec)
            .await?;

        Ok(())
    }

    pub async fn remove(
        uuid: Uuid,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<()> {
        let uuid = uuid.as_hyphenated().to_string();

        sqlx::query!(
            "
            DELETE FROM minecraft_users WHERE uuid = $1
            ",
            uuid,
        )
        .execute(exec)
        .await?;

        Ok(())
    }
}

impl Serialize for Credentials {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // Opportunistically hydrate the profile with its online data if possible for frontend
        // consumption, transparently handling all the possible Tokio runtime states the current
        // thread may be in the most efficient way
        let profile = match Handle::try_current().ok() {
            Some(runtime)
                if runtime.runtime_flavor() == RuntimeFlavor::CurrentThread =>
            {
                runtime.block_on(self.maybe_online_profile())
            }
            Some(runtime) => task::block_in_place(|| {
                runtime.block_on(self.maybe_online_profile())
            }),
            None => tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_or_else(
                    |_| {
                        MaybeOnlineMinecraftProfile::Offline(
                            &self.offline_profile,
                        )
                    },
                    |runtime| runtime.block_on(self.maybe_online_profile()),
                ),
        };

        let mut ser = serializer.serialize_struct("Credentials", 5)?;
        ser.serialize_field("profile", &*profile)?;
        ser.serialize_field("access_token", &self.access_token)?;
        ser.serialize_field("refresh_token", &self.refresh_token)?;
        ser.serialize_field("expires", &self.expires)?;
        ser.serialize_field("active", &self.active)?;
        ser.end()
    }
}

pub struct DeviceTokenPair {
    pub token: DeviceToken,
    pub key: DeviceTokenKey,
}

impl DeviceTokenPair {
    #[tracing::instrument(skip(exec))]
    async fn refresh_and_get_device_token(
        current_date: DateTime<Utc>,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite> + Copy,
    ) -> crate::Result<(Self, DateTime<Utc>)> {
        let pair = Self::get(exec).await?;

        if let Some(mut pair) = pair {
            if pair.token.not_after > current_date {
                Ok((pair, current_date))
            } else {
                let res = device_token(&pair.key, current_date).await?;

                pair.token = res.value;
                pair.upsert(exec).await?;

                Ok((pair, res.date))
            }
        } else {
            let key = generate_key()?;
            let res = device_token(&key, current_date).await?;

            let pair = Self {
                key,
                token: res.value,
            };

            pair.upsert(exec).await?;

            Ok((pair, res.date))
        }
    }

    async fn get(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<Option<Self>> {
        let res = sqlx::query!(
            r#"
            SELECT
                uuid, private_key, x, y, issue_instant, not_after, token, json(display_claims) as "display_claims!: serde_json::Value"
            FROM minecraft_device_tokens
            "#
        )
            .fetch_optional(exec)
            .await?;

        if let Some(x) = res
            && let Ok(uuid) = Uuid::parse_str(&x.uuid)
            && let Ok(private_key) = SigningKey::from_pkcs8_pem(&x.private_key)
        {
            return Ok(Some(Self {
                token: DeviceToken {
                    issue_instant: Utc
                        .timestamp_opt(x.issue_instant, 0)
                        .single()
                        .unwrap_or_else(Utc::now),
                    not_after: Utc
                        .timestamp_opt(x.not_after, 0)
                        .single()
                        .unwrap_or_else(Utc::now),
                    token: x.token,
                    display_claims: serde_json::from_value(x.display_claims)
                        .unwrap_or_default(),
                },
                key: DeviceTokenKey {
                    id: uuid,
                    key: private_key,
                    x: x.x,
                    y: x.y,
                },
            }));
        }

        Ok(None)
    }

    pub async fn upsert(
        &self,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<()> {
        let uuid = self.key.id.as_hyphenated().to_string();
        let issue_instant = self.token.issue_instant.timestamp();
        let not_after = self.token.not_after.timestamp();
        let key = self
            .key
            .key
            .to_pkcs8_pem(LineEnding::default())
            .map_err(MinecraftAuthenticationError::PEMSerialize)?
            .to_string();
        let display_claims = serde_json::to_string(&self.token.display_claims)?;

        sqlx::query!(
            "
            INSERT INTO minecraft_device_tokens (id, uuid, private_key, x, y, issue_instant, not_after, token, display_claims)
            VALUES (0, $1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (id) DO UPDATE SET
                uuid = $1,
                private_key = $2,
                x = $3,
                y = $4,
                issue_instant = $5,
                not_after = $6,
                token = $7,
                display_claims = jsonb($8)
            ",
            uuid,
            key,
            self.key.x,
            self.key.y,
            issue_instant,
            not_after,
            self.token.token,
            display_claims,
        )
            .execute(exec)
            .await?;

        Ok(())
    }
}

const MICROSOFT_CLIENT_ID: &str = "00000000402b5328";
const AUTH_REPLY_URL: &str = "https://login.live.com/oauth20_desktop.srf";
const REQUESTED_SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
pub const MINECRAFT_SERVICES_USER_AGENT: &str =
    "Modrinth App (support@modrinth.com; https://modrinth.com/app)";

pub struct RequestWithDate<T> {
    pub date: DateTime<Utc>,
    pub value: T,
}

// flow steps
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct DeviceToken {
    pub issue_instant: DateTime<Utc>,
    pub not_after: DateTime<Utc>,
    pub token: String,
    pub display_claims: HashMap<String, serde_json::Value>,
}

#[tracing::instrument(skip(key))]
pub async fn device_token(
    key: &DeviceTokenKey,
    current_date: DateTime<Utc>,
) -> Result<RequestWithDate<DeviceToken>, MinecraftAuthenticationError> {
    let res = send_signed_request(
        None,
        "https://device.auth.xboxlive.com/device/authenticate",
        "/device/authenticate",
        json!({
            "Properties": {
                "AuthMethod": "ProofOfPossession",
                "Id": format!("{{{}}}", key.id.to_string().to_uppercase()),
                "DeviceType": "Win32",
                "Version": "10.16.0",
                "ProofKey": {
                    "kty": "EC",
                    "x": key.x,
                    "y": key.y,
                    "crv": "P-256",
                    "alg": "ES256",
                    "use": "sig"
                }
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"

        }),
        key,
        MinecraftAuthStep::GetDeviceToken,
        current_date,
    )
    .await?;

    Ok(RequestWithDate {
        date: res.current_date,
        value: res.body,
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RedirectUri {
    pub msa_oauth_redirect: String,
}

#[tracing::instrument(skip(key))]
async fn sisu_authenticate(
    token: &str,
    challenge: &str,
    key: &DeviceTokenKey,
    current_date: DateTime<Utc>,
) -> Result<(String, RequestWithDate<RedirectUri>), MinecraftAuthenticationError>
{
    let res = send_signed_request::<RedirectUri>(
        None,
        "https://sisu.xboxlive.com/authenticate",
        "/authenticate",
        json!({
          "AppId": MICROSOFT_CLIENT_ID,
          "DeviceToken": token,
          "Offers": [
            REQUESTED_SCOPE
          ],
          "Query": {
            "code_challenge": challenge,
            "code_challenge_method": "S256",
            "state": generate_oauth_challenge(),
            "prompt": "select_account"
          },
          "RedirectUri": AUTH_REPLY_URL,
          "Sandbox": "RETAIL",
          "TokenType": "code",
          "TitleId": "1794566092",
        }),
        key,
        MinecraftAuthStep::SisuAuthenticate,
        current_date,
    )
    .await?;

    let session_id = res
        .headers
        .get("X-SessionId")
        .and_then(|x| x.to_str().ok())
        .ok_or_else(|| MinecraftAuthenticationError::NoSessionId)?
        .to_string();

    Ok((
        session_id,
        RequestWithDate {
            date: res.current_date,
            value: res.body,
        },
    ))
}

#[derive(Deserialize)]
struct OAuthToken {
    // pub token_type: String,
    pub expires_in: u64,
    // pub scope: String,
    pub access_token: String,
    pub refresh_token: String,
    // pub user_id: String,
    // pub foci: String,
}

#[tracing::instrument]
async fn oauth_token(
    code: &str,
    verifier: &str,
) -> Result<RequestWithDate<OAuthToken>, MinecraftAuthenticationError> {
    let mut query = HashMap::new();
    query.insert("client_id", MICROSOFT_CLIENT_ID);
    query.insert("code", code);
    query.insert("code_verifier", verifier);
    query.insert("grant_type", "authorization_code");
    query.insert("redirect_uri", AUTH_REPLY_URL);
    query.insert("scope", REQUESTED_SCOPE);

    let res = auth_retry(|| {
        INSECURE_REQWEST_CLIENT
            .post("https://login.live.com/oauth20_token.srf")
            .header("Accept", "application/json")
            .form(&query)
            .send()
    })
    .await
    .map_err(|source| MinecraftAuthenticationError::Request {
        source,
        step: MinecraftAuthStep::GetOAuthToken,
    })?;

    let status = res.status();
    let current_date = get_date_header(res.headers());
    let text = res.text().await.map_err(|source| {
        MinecraftAuthenticationError::Request {
            source,
            step: MinecraftAuthStep::GetOAuthToken,
        }
    })?;

    let body = serde_json::from_str(&text).map_err(|source| {
        MinecraftAuthenticationError::DeserializeResponse {
            source,
            raw: text,
            step: MinecraftAuthStep::GetOAuthToken,
            status_code: status,
        }
    })?;

    Ok(RequestWithDate {
        date: current_date,
        value: body,
    })
}

#[tracing::instrument]
async fn oauth_refresh(
    refresh_token: &str,
) -> Result<RequestWithDate<OAuthToken>, MinecraftAuthenticationError> {
    let mut query = HashMap::new();
    query.insert("client_id", MICROSOFT_CLIENT_ID);
    query.insert("refresh_token", refresh_token);
    query.insert("grant_type", "refresh_token");
    query.insert("redirect_uri", AUTH_REPLY_URL);
    query.insert("scope", REQUESTED_SCOPE);

    let res = auth_retry(|| {
        INSECURE_REQWEST_CLIENT
            .post("https://login.live.com/oauth20_token.srf")
            .header("Accept", "application/json")
            .form(&query)
            .send()
    })
    .await
    .map_err(|source| MinecraftAuthenticationError::Request {
        source,
        step: MinecraftAuthStep::RefreshOAuthToken,
    })?;

    let status = res.status();
    let current_date = get_date_header(res.headers());
    let text = res.text().await.map_err(|source| {
        MinecraftAuthenticationError::Request {
            source,
            step: MinecraftAuthStep::RefreshOAuthToken,
        }
    })?;

    let body = serde_json::from_str(&text).map_err(|source| {
        MinecraftAuthenticationError::DeserializeResponse {
            source,
            raw: text,
            step: MinecraftAuthStep::RefreshOAuthToken,
            status_code: status,
        }
    })?;

    Ok(RequestWithDate {
        date: current_date,
        value: body,
    })
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct SisuAuthorize {
    // pub authorization_token: DeviceToken,
    // pub device_token: String,
    // pub sandbox: String,
    pub title_token: DeviceToken,
    pub user_token: DeviceToken,
    // pub web_page: String,
}

#[tracing::instrument(skip(key))]
async fn sisu_authorize(
    session_id: Option<&str>,
    access_token: &str,
    device_token: &str,
    key: &DeviceTokenKey,
    current_date: DateTime<Utc>,
) -> Result<RequestWithDate<SisuAuthorize>, MinecraftAuthenticationError> {
    let res = send_signed_request(
        None,
        "https://sisu.xboxlive.com/authorize",
        "/authorize",
        json!({
            "AccessToken": format!("t={access_token}"),
            "AppId": MICROSOFT_CLIENT_ID,
            "DeviceToken": device_token,
            "ProofKey": {
                "kty": "EC",
                "x": key.x,
                "y": key.y,
                "crv": "P-256",
                "alg": "ES256",
                "use": "sig"
            },
            "Sandbox": "RETAIL",
            "SessionId": session_id,
            "SiteName": "user.auth.xboxlive.com",
            "RelyingParty": "http://xboxlive.com",
            "UseModernGamertag": true
        }),
        key,
        MinecraftAuthStep::SisuAuthorize,
        current_date,
    )
    .await?;

    Ok(RequestWithDate {
        date: res.current_date,
        value: res.body,
    })
}

#[tracing::instrument(skip(key))]
async fn xsts_authorize(
    authorize: SisuAuthorize,
    device_token: &str,
    key: &DeviceTokenKey,
    current_date: DateTime<Utc>,
) -> Result<RequestWithDate<DeviceToken>, MinecraftAuthenticationError> {
    let res = send_signed_request(
        None,
        "https://xsts.auth.xboxlive.com/xsts/authorize",
        "/xsts/authorize",
        json!({
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT",
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [authorize.user_token.token],
                "DeviceToken": device_token,
                "TitleToken": authorize.title_token.token,
            },
        }),
        key,
        MinecraftAuthStep::XstsAuthorize,
        current_date,
    )
    .await?;

    Ok(RequestWithDate {
        date: res.current_date,
        value: res.body,
    })
}

#[derive(Deserialize)]
struct MinecraftToken {
    // pub username: String,
    pub access_token: String,
    // pub token_type: String,
    // pub expires_in: u64,
}

#[tracing::instrument]
async fn minecraft_token(
    token: DeviceToken,
) -> Result<MinecraftToken, MinecraftAuthenticationError> {
    let uhs = token
        .display_claims
        .get("xui")
        .and_then(|x| x.get(0))
        .and_then(|x| x.get("uhs"))
        .and_then(|x| x.as_str().map(String::from))
        .ok_or_else(|| MinecraftAuthenticationError::NoUserHash)?;

    let token = token.token;

    let res = auth_retry(|| {
        INSECURE_REQWEST_CLIENT
            .post("https://api.minecraftservices.com/launcher/login")
            .header("Accept", "application/json")
            .header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
            .json(&json!({
                "platform": "PC_LAUNCHER",
                "xtoken": format!("XBL3.0 x={uhs};{token}"),
            }))
            .send()
    })
    .await
    .map_err(|source| MinecraftAuthenticationError::Request {
        source,
        step: MinecraftAuthStep::MinecraftToken,
    })?;

    let status = res.status();
    let text = res.text().await.map_err(|source| {
        MinecraftAuthenticationError::Request {
            source,
            step: MinecraftAuthStep::MinecraftToken,
        }
    })?;

    serde_json::from_str(&text).map_err(|source| {
        MinecraftAuthenticationError::DeserializeResponse {
            source,
            raw: text,
            step: MinecraftAuthStep::MinecraftToken,
            status_code: status,
        }
    })
}

#[derive(
    sqlx::Type, Deserialize, Serialize, Debug, Copy, Clone, PartialEq, Eq,
)]
#[serde(rename_all = "UPPERCASE")]
#[sqlx(rename_all = "UPPERCASE")]
pub enum MinecraftSkinVariant {
    /// The classic player model, with arms that are 4 pixels wide.
    Classic,
    /// The slim player model, with arms that are 3 pixels wide.
    Slim,
    /// The player model is unknown.
    #[serde(other)]
    Unknown, // Defensive handling of unexpected Mojang API return values to
             // prevent breaking the entire profile parsing
}

#[derive(Deserialize, Serialize, Debug, Copy, Clone, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum MinecraftCharacterExpressionState {
    /// This expression is selected for being displayed ingame.
    ///
    /// At the moment, at most one expression can be selected at a time.
    Active,
    /// This expression is not selected for being displayed ingame.
    Inactive,
    /// The expression selection status is unknown.
    #[serde(other)]
    Unknown, // Defensive handling of unexpected Mojang API return values to
             // prevent breaking the entire profile parsing
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MinecraftSkin {
    /// The UUID of this skin object.
    ///
    /// As of 2025-04-08, in the production Mojang profile endpoint this UUID
    /// changes every time the player changes their skin, even if the skin
    /// texture is the same as before.
    pub id: Uuid,
    /// The selection state of the skin.
    ///
    /// As of 2025-04-08, in the production Mojang profile endpoint this
    /// is always `ACTIVE`, as only a single skin representing the current
    /// skin is returned.
    pub state: MinecraftCharacterExpressionState,
    /// The URL to the skin texture.
    ///
    /// As of 2025-04-08, in the production Mojang profile endpoint the file
    /// name for this URL is a hash of the skin texture, so that different
    /// players using the same skin texture will share a texture URL.
    pub url: Arc<Url>,
    /// A hash of the skin texture.
    ///
    /// As of 2025-04-08, in the production Mojang profile endpoint this
    /// is always set and the same as the file name of the skin texture URL.
    #[serde(
        default, // Defensive handling of unexpected Mojang API return values to
                 // prevent breaking the entire profile parsing
        rename = "textureKey"
    )]
    pub texture_key: Option<Arc<str>>,
    /// The player model variant this skin is for.
    pub variant: MinecraftSkinVariant,
    /// User-friendly name for the skin.
    ///
    /// As of 2025-04-08, in the production Mojang profile endpoint this is
    /// only set if the player has not set a custom skin, and this skin object
    /// is therefore the default skin for the player's UUID.
    #[serde(
        default,
        rename = "alias",
        deserialize_with = "normalize_skin_alias_case"
    )]
    pub name: Option<String>,
}

impl MinecraftSkin {
    /// Robustly computes the texture key for this skin, falling back to its
    /// URL file name and finally to the skin UUID when necessary.
    pub fn texture_key(&self) -> Arc<str> {
        self.texture_key.as_ref().cloned().unwrap_or_else(|| {
            self.url
                .path_segments()
                .and_then(|mut path_segments| {
                    path_segments.next_back().map(String::from)
                })
                .unwrap_or_else(|| self.id.as_simple().to_string())
                .into()
        })
    }
}

fn normalize_skin_alias_case<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    // Skin aliases have been spotted to be returned in all caps, so make sure
    // they are normalized to a prettier title case
    Ok(<Option<Cow<'_, str>>>::deserialize(deserializer)?
        .map(|alias| alias.to_title_case()))
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MinecraftCape {
    /// The UUID of the cape.
    pub id: Uuid,
    /// The selection state of the cape.
    pub state: MinecraftCharacterExpressionState,
    /// The URL to the cape texture.
    pub url: Arc<Url>,
    /// The user-friendly name for the cape.
    #[serde(rename = "alias")]
    pub name: Arc<str>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct MinecraftProfile {
    /// The UUID of the player.
    #[serde(default)]
    pub id: Uuid,
    /// The username of the player.
    pub name: String,
    /// The skins the player is known to have.
    ///
    /// As of 2025-04-08, in the production Mojang profile endpoint every
    /// player has a single skin.
    pub skins: Vec<MinecraftSkin>,
    /// The capes the player is known to have.
    pub capes: Vec<MinecraftCape>,
    /// The instant when the profile was fetched. See also [Self::is_fresh].
    #[serde(skip)]
    pub fetch_time: Option<Instant>,
}

impl MinecraftProfile {
    /// Checks whether the profile data is fresh (i.e., highly likely to be
    /// up-to-date because it was fetched recently) or stale. If it is not
    /// known when this profile data has been fetched from Mojang servers (i.e.,
    /// `fetch_time` is `None`), the profile is considered stale.
    ///
    /// This can be used to determine if the profile data should be fetched again
    /// from the Mojang API: the vanilla launcher was seen refreshing profile
    /// data every 60 seconds when re-entering the skin selection screen, and
    /// external applications may change this data at any time.
    fn is_fresh(&self, max_age: std::time::Duration) -> bool {
        self.fetch_time.is_some_and(|last_profile_fetch_time| {
            Instant::now().saturating_duration_since(last_profile_fetch_time)
                < max_age
        })
    }

    /// Returns the currently selected skin for this profile.
    pub fn current_skin(&self) -> crate::Result<&MinecraftSkin> {
        Ok(self
            .skins
            .iter()
            .find(|skin| {
                skin.state == MinecraftCharacterExpressionState::Active
            })
            // There should always be one active skin, even when the player uses their default skin
            .ok_or_else(|| {
                ErrorKind::OtherError("No active skin found".into())
            })?)
    }

    /// Returns the currently selected cape for this profile.
    pub fn current_cape(&self) -> Option<&MinecraftCape> {
        self.capes.iter().find(|cape| {
            cape.state == MinecraftCharacterExpressionState::Active
        })
    }
}

pub enum MaybeOnlineMinecraftProfile<'profile> {
    /// An online profile, fetched from the Mojang API.
    Online(Arc<MinecraftProfile>),
    /// An offline profile, which has not been fetched from the Mojang API.
    Offline(&'profile MinecraftProfile),
}

impl Deref for MaybeOnlineMinecraftProfile<'_> {
    type Target = MinecraftProfile;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Online(profile) => profile,
            Self::Offline(profile) => profile,
        }
    }
}

#[tracing::instrument(skip(token))]
async fn minecraft_profile(
    token: &str,
) -> Result<MinecraftProfile, MinecraftAuthenticationError> {
    let res = auth_retry(|| {
        INSECURE_REQWEST_CLIENT
            .get("https://api.minecraftservices.com/minecraft/profile")
            .header("Accept", "application/json")
            .header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
            .bearer_auth(token)
            // Profiles may be refreshed periodically in response to user actions,
            // so we want each refresh to be fast
            .timeout(std::time::Duration::from_secs(10))
            .send()
    })
    .await
    .map_err(|source| MinecraftAuthenticationError::Request {
        source,
        step: MinecraftAuthStep::MinecraftProfile,
    })?;

    let status = res.status();
    let text = res.text().await.map_err(|source| {
        MinecraftAuthenticationError::Request {
            source,
            step: MinecraftAuthStep::MinecraftProfile,
        }
    })?;

    let mut profile =
        serde_json::from_str::<MinecraftProfile>(&text).map_err(|source| {
            MinecraftAuthenticationError::DeserializeResponse {
                source,
                raw: text,
                step: MinecraftAuthStep::MinecraftProfile,
                status_code: status,
            }
        })?;
    profile.fetch_time = Some(Instant::now());

    tracing::debug!(
        "Successfully fetched Minecraft profile for {}",
        profile.name
    );

    Ok(profile)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MinecraftEntitlements {}

#[tracing::instrument]
async fn minecraft_entitlements(
    token: &str,
) -> Result<MinecraftEntitlements, MinecraftAuthenticationError> {
    let res = auth_retry(|| {
		INSECURE_REQWEST_CLIENT
			.get(format!("https://api.minecraftservices.com/entitlements/license?requestId={}", Uuid::new_v4()))
			.header("Accept", "application/json")
			.header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
			.bearer_auth(token)
			.send()
	})
    .await.map_err(|source| MinecraftAuthenticationError::Request { source, step: MinecraftAuthStep::MinecraftEntitlements })?;

    let status = res.status();
    let text = res.text().await.map_err(|source| {
        MinecraftAuthenticationError::Request {
            source,
            step: MinecraftAuthStep::MinecraftEntitlements,
        }
    })?;

    serde_json::from_str(&text).map_err(|source| {
        MinecraftAuthenticationError::DeserializeResponse {
            source,
            raw: text,
            step: MinecraftAuthStep::MinecraftEntitlements,
            status_code: status,
        }
    })
}

// auth utils
#[tracing::instrument(skip(reqwest_request))]
async fn auth_retry<F>(
    reqwest_request: impl Fn() -> F,
) -> Result<reqwest::Response, reqwest::Error>
where
    F: Future<Output = Result<Response, reqwest::Error>>,
{
    const RETRY_COUNT: usize = 5; // Does command 9 times
    const RETRY_WAIT: std::time::Duration =
        std::time::Duration::from_millis(250);

    let mut resp = reqwest_request().await;
    for i in 0..RETRY_COUNT {
        match &resp {
            Ok(_) => {
                break;
            }
            Err(err) => {
                if err.is_connect() || err.is_timeout() {
                    if i < RETRY_COUNT - 1 {
                        tracing::debug!(
                            "Request failed with connect error, retrying...",
                        );
                        tokio::time::sleep(RETRY_WAIT).await;
                        resp = reqwest_request().await;
                    } else {
                        break;
                    }
                }
            }
        }
    }

    resp
}

pub struct DeviceTokenKey {
    pub id: Uuid,
    pub key: SigningKey,
    pub x: String,
    pub y: String,
}

#[tracing::instrument]
fn generate_key() -> Result<DeviceTokenKey, MinecraftAuthenticationError> {
    let uuid = Uuid::new_v4();

    let signing_key = SigningKey::random(&mut OsRng);
    let public_key = VerifyingKey::from(&signing_key);

    let encoded_point = public_key.to_encoded_point(false);

    Ok(DeviceTokenKey {
        id: uuid,
        key: signing_key,
        x: BASE64_URL_SAFE_NO_PAD.encode(
            encoded_point.x().ok_or_else(|| {
                MinecraftAuthenticationError::ReadingPublicKey
            })?,
        ),
        y: BASE64_URL_SAFE_NO_PAD.encode(
            encoded_point.y().ok_or_else(|| {
                MinecraftAuthenticationError::ReadingPublicKey
            })?,
        ),
    })
}

struct SignedRequestResponse<T> {
    pub headers: HeaderMap,
    pub current_date: DateTime<Utc>,
    pub body: T,
}

#[tracing::instrument(skip(key))]
async fn send_signed_request<T: DeserializeOwned>(
    authorization: Option<&str>,
    url: &str,
    url_path: &str,
    raw_body: serde_json::Value,
    key: &DeviceTokenKey,
    step: MinecraftAuthStep,
    current_date: DateTime<Utc>,
) -> Result<SignedRequestResponse<T>, MinecraftAuthenticationError> {
    let auth = authorization.map_or(Vec::new(), |v| v.as_bytes().to_vec());

    let body = serde_json::to_vec(&raw_body).map_err(|source| {
        MinecraftAuthenticationError::SerializeBody { source, step }
    })?;
    let time: u128 =
        { ((current_date.timestamp() as u128) + 11644473600) * 10000000 };

    let mut buffer = Vec::new();
    buffer.extend_from_slice(&1_u32.to_be_bytes()[..]);
    buffer.push(0_u8);
    buffer.extend_from_slice(&(time as u64).to_be_bytes()[..]);
    buffer.push(0_u8);
    buffer.extend_from_slice("POST".as_bytes());
    buffer.push(0_u8);
    buffer.extend_from_slice(url_path.as_bytes());
    buffer.push(0_u8);
    buffer.extend_from_slice(&auth);
    buffer.push(0_u8);
    buffer.extend_from_slice(&body);
    buffer.push(0_u8);

    let ecdsa_sig: Signature = key.key.sign(&buffer);

    let mut sig_buffer = Vec::new();
    sig_buffer.extend_from_slice(&1_i32.to_be_bytes()[..]);
    sig_buffer.extend_from_slice(&(time as u64).to_be_bytes()[..]);
    sig_buffer.extend_from_slice(&ecdsa_sig.r().to_bytes());
    sig_buffer.extend_from_slice(&ecdsa_sig.s().to_bytes());

    let signature = BASE64_STANDARD.encode(&sig_buffer);

    let res = auth_retry(|| {
        let mut request = INSECURE_REQWEST_CLIENT
            .post(url)
            .header("Content-Type", "application/json; charset=utf-8")
            .header("Accept", "application/json")
            .header("Signature", &signature);

        if url != "https://sisu.xboxlive.com/authorize" {
            request = request.header("x-xbl-contract-version", "1");
        }

        if let Some(auth) = authorization {
            request = request.header("Authorization", auth);
        }

        request.body(body.clone()).send()
    })
    .await
    .map_err(|source| MinecraftAuthenticationError::Request { source, step })?;

    let status = res.status();
    let headers = res.headers().clone();

    let current_date = get_date_header(&headers);

    let body = res.text().await.map_err(|source| {
        MinecraftAuthenticationError::Request { source, step }
    })?;

    let body = serde_json::from_str(&body).map_err(|source| {
        MinecraftAuthenticationError::DeserializeResponse {
            source,
            raw: body,
            step,
            status_code: status,
        }
    })?;
    Ok(SignedRequestResponse {
        headers,
        current_date,
        body,
    })
}

#[tracing::instrument]
fn get_date_header(headers: &HeaderMap) -> DateTime<Utc> {
    headers
        .get(reqwest::header::DATE)
        .and_then(|x| x.to_str().ok())
        .and_then(|x| DateTime::parse_from_rfc2822(x).ok())
        .map_or(Utc::now(), |x| x.with_timezone(&Utc))
}

#[tracing::instrument]
fn generate_oauth_challenge() -> String {
    let mut rng = rand::thread_rng();

    let bytes: Vec<u8> = (0..64).map(|_| rng.r#gen::<u8>()).collect();
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
