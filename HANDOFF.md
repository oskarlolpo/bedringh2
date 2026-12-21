# HANDOFF.md — Bedringh (`0.0.50` / Modrinth App `0.25.0` Selective Port)

## Objective
Update Bedringh to `0.0.50` with selective fixes and modal sizing improvements from `Modrinth App v0.25.0` (avoiding the controversial toolbar redesign and known `0.25.0` regressions), stabilize Windows Gradle CI builds, and fix `bedringh2` / upstream modal issues while preserving all Bedringh custom features (Horizon + native `.hmod`, Bedrock/GDK, KLauncher, TLauncher, Ely.by, Offline, Liquid Glass).

## Ported Upstream Version
- **Latest Checked Modrinth App Release:** `0.25.0` (`v0.25.0`, published `2026-12-18T19:18:27Z`)
- **Latest Bedringh Published Release:** `v0.0.49` (rebuilt and published `2026-12-18T05:53:01Z`)
- **Current Working Version:** `0.0.50` (`apps/app-frontend/package.json`, uncommitted)

## Changes Applied (`0.0.50` working tree)
- **Modal Sizing (`modrinth/code` `#8684` / `8619081`):**
  - `packages/ui/src/components/modal/NewModal.vue`: defined `--modal-max-width` and `--modal-width` CSS variables, switched to `calc(100dvh - 6rem)` / `calc(100vw - 6rem)` with mobile media fallback.
  - `packages/ui/src/components/modal/TabbedModal.vue`: added `height` prop (default `min(1024px, calc(100dvh - 6rem))`), removed inline `maxWidth` workaround now that `--modal-max-width` exists in `NewModal.vue`.
  - `packages/ui/src/components/modal/update-all-modal/index.vue`: resized from `1200px` to `1024px` and switched content container to dynamic `100dvh - 17rem` bounds.
  - `apps/app-frontend/src/components/ui/ExportModal.vue`, `apps/app-frontend/src/features/settings/syncing/game-settings-modal/index.vue`, `apps/app-frontend/src/features/settings/syncing/servers-modal.vue`, `packages/ui/src/layouts/shared/content-tab/components/managed-content-modal/index.vue`, `packages/ui/src/layouts/shared/content-tab/components/modals/content-updater-modal/index.vue`: replaced manual `95vw`/`95vh` calc strings with explicit sizes capped by `NewModal.vue`.
- **Windows Sandbox & Gradle CI Stability:**
  - `packages/modrinth-sandbox/agent/build.gradle`: added `addMultiReleaseAttribute = false` (`modrinth/code` `#8694` / `46880e1`).
  - `packages/modrinth-sandbox/build.rs` and `packages/app-lib/build.rs`: added 1 automatic retry after 2s when Gradle exits non-zero (mitigates `Timeout waiting to connect to the Gradle daemon` and `#8730` transient Windows failures).
- **Bugfixes & Cleanup:**
  - `apps/app-frontend/src/pages/instance/components/settings-modal/general-settings.vue` & `apps/app-frontend/src/components/ui/instance_settings/GeneralSettings.vue`: close instance settings modal on delete (`modrinth/code#8666`).
  - `packages/app-lib/src/launcher/mod.rs`: changed `refresh_installed_version_info` `force` flag from `Some(true)` to `Some(false)` to stop re-downloading every installed version JSON on each startup (`modrinth/code#8649`).
  - `apps/app-frontend/src/locales/en-US/index.json`: fixed pluralization for `app.instance.mods.projects-were-added`.
  - `packages/app-lib/src/launcher/horizon_mods.rs`: moved `by_id` initialization inside the `remote` parse branch to eliminate `unused_assignments` warning.
  - `apps/app-frontend/src/features/settings/app-settings-modal/index.vue`: updated upstream label to `Modrinth App 0.25.0`.
  - `apps/app-frontend/package.json` & `CHANGELOG.md`: bumped to `0.0.50` and documented changes.

## Intentionally Skipped from `v0.25.0`
- Toolbar redesigns (`Content`, `Files`, `Library`, `Discover`, `Worlds` → `Quickplay`) due to UX regressions and open upstream bugs (`#8719`, `#8717`, `#8718`, `#8728`, `#8716`).
- Server-only `apps/labrinth` commits.

## Verified Facts & Checks
- `.\node_modules\.bin\vue-tsc.cmd --noEmit` (`apps/app-frontend`): **exit code 0**.
- `.\node_modules\.bin\vite.cmd build` (`apps/app-frontend`): **exit code 0** (`built in 48.43s`).
- `cargo check -p theseus`: cancelled while `Blocking waiting for file lock on build directory` because `pnpm app:dev` was running.

## Open Issues Checked
- `oskarlolpo/bedringh2` `#3` and `#4`: closed as `completed` with comments referencing `v0.0.47` (`e3f630fcf`, `716533806`, `b0efa09b9`).
- `modrinth/code` issues audited: fixed `#8666`, `#8649`, `#8694`, `#8684`, and mitigated `#8730` Gradle retries; intentionally skipped `v0.25.0` toolbar redesign regressions (`#8716`, `#8717`, `#8718`, `#8719`, `#8728`).

## Next Step
1. Verify modal sizing live in the running `pnpm app:dev` window (App Settings, Update All, Export, Servers, Content Updater).
2. Run `cargo check -p theseus -p modrinth-sandbox` once `pnpm app:dev` is stopped (or after hot-reload).
3. Decide whether to close `bedringh2` issues `#3`/`#4`, optionally add more features (Horizon sounds/native cleanup or Crash Analyzer), and commit/tag `v0.0.50`.
