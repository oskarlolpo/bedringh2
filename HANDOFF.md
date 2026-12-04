# HANDOFF.md — Bedringh (Modrinth App 0.24.0 Port)

## Objective
Port Modrinth App `0.24.0` (`F:\minecraft project\bedringh\updates\code-0.24.0`) into `F:\minecraft project\bedringh\bedringh` while preserving all Bedringh custom features (Bedrock/GDK, KLauncher, TLauncher, Ely.by, Bedringh local Yggdrasil `authlib-injector`, VDS tunnel) and publish a hidden GitHub Draft Pre-release for `oskarlolpo`.

## Verified Facts
- **Git Branch & Commit:** `feat/modrinth-0.23.6-preview` at commit `a97bdc416` (`git push origin feat/modrinth-0.23.6-preview`, exit `0`).
- **Ported 0.24.0 Features:**
  - `packages/modrinth-sandbox`: ported and adapted to workspace `rand 0.8.5` (`rand::Rng`, `rand::RngCore`, `rand::distributions::Alphanumeric`, `rand::thread_rng()`).
  - `packages/app-lib` & `apps/app`: `sandbox_settings` SQLite migration (`20261116120000_sandbox-settings.sql`), `.sqlx/*.json`, `SandboxSettings` / `SandboxMode` / `SandboxOverrides`, `DirectoryInfo::launcher_files_dir` & `DirectoryInfo::instance_data_dir`, `launcher/sandbox.rs`, `launcher/mod.rs` (preserving KLauncher/TLauncher/Bedringh/Ely.by injections), `state/process.rs` (`SpawnedChild` / `ProcessExitStatus`), `settings_sandbox_unavailable_reason` Tauri command.
  - `apps/app-frontend` & `packages/ui` & `packages/assets`: `features/sandbox/*`, `sandbox-settings.vue` (app & instance), `settings-source-header.vue`, `use-settings-source.ts`, immediate auto-save settings refactoring, `UploadProgressModal`, `UserPenIcon`, `ShieldOffIcon`, `useGlobals`, `getSandboxUnavailableReason`, and merged 33-language locales (preserving Bedringh custom `ru-RU` keys).
- **Local Checks:**
  - `vite build` (`apps/app-frontend`): `VITE_EXIT=0`.
  - `cargo check -p modrinth-sandbox -p theseus -p theseus_gui`: `CARGO_EXIT=0` (with 3 pre-existing `sha2::digest::generic_array` deprecation warnings).
- **CI Build & Draft Pre-release:**
  - `theseus-build.yml` run `47145051917` (`app-version-override=0.0.45-pre.2`) completed `Build (windows-latest)` in `25m20s`, `WATCH_EXIT=0`.
  - Downloaded `Bedringh_0.0.45-pre.2_x64-setup.exe` (`DL_EXIT=0`) and created hidden Draft Pre-release `v0.0.45-pre.2` (`REL_EXIT=0`): https://github.com/oskarlolpo/bedringh2/releases/tag/untagged-4f5a495a8ed90cb606ce

## Not Yet Verified
- Runtime behavior of `Bedringh_0.0.45-pre.2_x64-setup.exe` in a live Windows launch (including Sandboxing on/off, Java/Minecraft launch with Bedringh/KLauncher/TLauncher/Ely.by auth, Bedrock tab, and auto-save settings).

## Next Step
1. Download and run `Bedringh_0.0.45-pre.2_x64-setup.exe` from the Draft Pre-release on Windows, test app settings auto-save, Sandboxing tab/toggle, and launching an instance.
