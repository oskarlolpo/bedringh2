# HANDOFF.md — Bedringh (Modrinth App 0.24.2 Port)

## Objective
Port Modrinth App `0.24.1` and `0.24.2` (`modrinth/code` `v0.24.0..v0.24.2`) into `F:\minecraft project\bedringh\bedringh` while preserving all Bedringh custom features (Bedrock/GDK, Horizon + native `.hmod` compilation, KLauncher, TLauncher, Ely.by, Offline, Bedringh settings tab, Liquid Glass, Authlib Injector / local Yggdrasil, VDS tunnel) and publish a hidden GitHub Draft Pre-release (`--draft --prerelease`) in `oskarlolpo/bedringh2`.

## Ported Upstream Version
- **Latest Ported Modrinth App Version:** `0.24.2` (`v0.24.2`, tag checked `2026-12-17`)

## Split Changelog (`0.0.48-pre.1` / Base `0.24.0` → `0.24.2`)

### Bedringh Features & Fixes
- **Horizon Native Mods Compiler (`packages/app-lib/src/launcher/horizon_native.rs`, `horizon_mods.rs`, `horizon.rs`, `apps/app/src/api/bedrock.rs`, `apps/app-frontend/src/pages/instance/content/index.vue`):**
  - Automatic download & SHA-256 cached verification of `horizon-launcher.exe` (`launcher@0.2.107`) and SDK base `nightly-2026-11-22-f1bb66f` with 26.3 resource preparation (`apps/app-frontend/src/helpers/metadata.js`).
  - Detection of native `.hmod` packages (`has_native_code`), preserving full `horizon-mod.toml` / WASM manifests during install, auto-building custom `native-<hash>/horizon-client.exe` prior to launch, and surfacing `horizon_native_status` / `horizon_build_native_mods` controls in the Horizon instance Content tab.
- **Horizon Skins & Capes (`packages/app-lib/src/launcher/horizon.rs`):** passing selected offline skin (`HORIZON_OFFLINE_SKIN`, `HORIZON_OFFLINE_SKIN_MODEL`) and cape (`HORIZON_OFFLINE_CAPE`) into `horizon-client.exe` with HD skin downscaling to 64x64 / 64x32.
- **Preserved Bedringh Integrations:** KLauncher, TLauncher, Ely.by, Offline accounts, Bedrock/GDK unlocker & launch path, Bedringh settings tab, Accent Color picker, Chibi avatar & Liquid Glass theme styles, Authlib Injector / local Yggdrasil, and custom `ru-RU` locale entries.

### Modrinth App `0.24.1` & `0.24.2` Ported Changes
- **Duplicating Instances (`apps/app-frontend/src/features/instances/duplicate-instance-modal.vue`, `duplicate-instance-context.ts`, `icon-editor-modal/index.vue`, `apps/app/src/api/install.rs`, `packages/app-lib/src/install/{mod.rs,model.rs,runner.rs}`):**
  - Added `DuplicateInstanceModal` allowing custom instance name and icon selection (upload, randomize, customize, or automatic background recolor of generated icons) when duplicating an instance.
- **Context Menus & Keyboard Navigation (`packages/ui/src/components/base/buttons/ContextMenu.vue`, `packages/ui/src/utils/context-menu-event.ts`, `apps/app-frontend/src/features/instances/use-instance-menu.ts`, `QuickInstanceSwitcher.vue`, `InstanceItem.vue`, `components/ui/library/*`, `pages/instance/components/page-header/index.vue`, `pages/instance/layout.vue`):**
  - Unified instance context menus across sidebar quick switcher, home recent instances, library cards, and instance header (added **Settings** via `?settings=true`, **Create shortcut**, **Duplicate**, **New group** in group context menu, and dynamic `Shift` key toggle between **Open folder** and **Copy path**).
  - Added `Shift+Enter` keyboard context menu activation on focused instance elements with `Esc` / `Tab` focus restoration.
- **Light Mode & UI Polish (`packages/assets/styles/{variables.scss,classes.scss}`, `packages/tooling-config/tailwind/tailwind-preset.ts`, `packages/ui/src/styles/tailwind-utilities.css`, `packages/ui` & `apps/app-frontend` components):**
  - Added card elevation shadows (`--shadow-card`, `card-surface`), improved checkbox/avatar/skin-card surface tokens, and updated `Toggle.vue` knob color (`bg-brand-inverted`) across light/dark/oled/retro modes.
- **App Zoom Dev Feature Flag (`packages/app-lib/migrations/20261217120000_app-zoom.sql`, `packages/app-lib/src/state/settings.rs`, `packages/ui/src/layouts/shared/appearance-settings/*`, `apps/app-frontend/src/{App.vue,app/runtime/use-app-zoom.ts,platform/webview.ts,features/settings/display/appearance-settings.vue}`):**
  - Added `app_zoom` setting (50–200%, default 100%) gated behind the `app_zoom` dev-mode feature flag, with debounced saving and Webview scaling via `getCurrentWebview().setZoom`.
- **Bugfixes (`0.24.1` & `0.24.2`):**
  - **Java 8 Fabric Launch (`packages/app-lib/src/launcher/args.rs`):** strip `-XX:-UseBASE64Intrinsics` on Java `< 17`.
  - **26.4 Assets Index SHA-1 Cache Validation (`packages/app-lib/src/launcher/{download.rs,mod.rs}`):** validate cached `assets/indexes/*.json` SHA-1 before launch and preserve raw downloaded bytes, with warning fallback to cached copy on offline/network failure.
  - **Auth Refresh Race (`packages/app-lib/src/state/minecraft_auth.rs`):** per-account refresh locking (`REFRESH_STATES`), 30s backoff on transient errors (`429`/`5xx`/network), and removal of background refresh inside `Credentials::get_active()`.
  - **Deleted Shared Instance Invites (`use-shared-instance-invite-handler.ts`):** automatically mark invite notifications read when the target shared instance no longer exists (`deleted`).
  - **Project Under Review Badge (`ProjectPageHeader.vue`, `pages/project/Index.vue`):** show review status badge only when `projectV3?.status` is visible to members/staff.
  - **Optimistic User Preferences (`packages/ui/src/providers/user-preferences.ts`, `packages/api-client/src/modules/labrinth/types.ts`):** preserve pending preference mutations across concurrent updates (`DismissalPreferences` added).
  - **API Client Home Notifs (`packages/api-client/src/modules/labrinth/state/index.ts`):** updated `homePageNotifs` to use `Versions.v2.Version[]` from recent carousel projects.
  - **Locales (`apps/app-frontend/src/locales/*`, `packages/ui/src/locales/*`):** merged Crowdin & `0.24.2` locale additions/updates while preserving all Bedringh custom `ru-RU` and legacy UI keys.

## Verified Facts
- **Git Branch & Commit:** `feat/modrinth-0.23.6-preview` at commit `07ff5ee1d` (`git push origin feat/modrinth-0.23.6-preview`, exit `0`).
- **Local Checks:**
  - `pnpm --filter @modrinth/app-frontend exec vite build`: exit `0` (`built in 1m 4s`).
  - `cargo check -p modrinth-sandbox -p theseus -p theseus_gui`: exit `0` (`Finished 'dev' profile in 6m 14s`; 4 pre-existing/unrelated warnings in `acquire_content.rs`, `content_hash.rs`, `verified_files.rs`, `horizon_mods.rs`).
- **CI Build & Draft Pre-release:**
  - `theseus-build.yml` run `50096525969` (`app-version-override=0.0.48-pre.1`, `create-draft-prerelease=false`) completed `Build (windows-latest)` in `16m21s`, exit `0`. Local download of the CI artifact from `productionresultssa31.blob.core.windows.net` timed out (`curl: (28)` after 90s at `48089 / 27885746` bytes).
  - `theseus-build.yml` run `50102260502` (`app-version-override=0.0.48-pre.1`, `create-draft-prerelease=true`) completed `Build (windows-latest)` in `22m59s` (`WATCH_EXIT=0`) and created hidden Draft Pre-release `v0.0.48-pre.1` (`id: 486717539`, `draft: true`, `prerelease: true`) with `Bedringh_0.0.48-pre.1_x64-setup.exe` (`27,895,318` bytes): https://github.com/oskarlolpo/bedringh2/releases/tag/untagged-9e938ec67abdef3ea3b0

## Not Yet Verified
- Live Windows runtime verification of `Bedringh_0.0.48-pre.1_x64-setup.exe` (Horizon native mod compilation, Java 8 Fabric launch, Duplicate Instance modal, `Shift+Enter` context menus, Light Mode card surfaces, and `app_zoom` feature flag).

## Next Step
1. Download and run `Bedringh_0.0.48-pre.1_x64-setup.exe` from the Draft Pre-release on Windows, test instance duplication modal, `Shift+Enter` context menus, Light Mode card shadows, and Horizon native mod compilation.
