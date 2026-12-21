# HANDOFF.md — Bedringh (`0.0.50` / Full Modrinth App `0.25.0` Port)

## Objective
Full port of **Modrinth App `v0.25.0`** (`modrinth/code` tag `v0.25.0`) into Bedringh (`0.0.50`, branch `feat/modrinth-0.23.6-preview`) while preserving all Bedringh custom features (Horizon + native `.hmod`, Bedrock/GDK, KLauncher, TLauncher, Ely.by, Offline, Authlib Injector, Liquid Glass, 16 Accent Colors, Chibi avatar, HD/animated skins & capes, custom `ru-RU` locale), and fixing runtime regressions found in `pnpm app:dev`.

## Verified Facts & Build Status
- **Frontend build** (`apps/app-frontend`): `.\node_modules\.bin\vite.cmd build` → **EXIT=0** (`built in 29.11s`, 4887 modules transformed; only existing Sass `@import` deprecations, ace-builds directive warnings, and `normalizeLoaderAlias`/`getCompatibleLoaderAliases` namespace conflict warnings).
- **Rust check** (workspace root): `cargo check -p theseus -p theseus_gui` → **EXIT=0** (`3m 12s`, 0 errors, 3 `GenericArray::as_slice` deprecation warnings).
- **Horizon diagnostics (measured from `%APPDATA%\com.bedringh.app`):**
  - `Horizon 26.3 (5)`: install job `0ea2a79f-b431-4910-92ae-62d0a7ed537d` started `2026-12-21T07:25:42Z` (14:25:42 local) and stopped at `07:28:15Z` (14:28:15 local) with `app_closed` (app closed/restarted while downloading). Rollback deleted the partial profile (`profiles\Horizon 26.3 (5)` does not exist). `caches\horizon\builds\nightly-2026-12-20-c666da0` was created at `14:26:09`. The excerpt attached in the install report came from the last file in `launcher_logs\` (`session_20261220_234540.log`, last written `21.12.2026 01:57:40`), unrelated to the 14:25 install.
  - `Horizon 26.3 (4)`: the only crash report is old (`crash-reports\crash-2026-12-16_19.36.19-client.txt`, `unknown option --game-dir` on `v0.2.97`). The latest run (`logs\launcher_log.txt`, `2026-12-16 20:51:17`) loaded 1 wasm mod + 3 content mods and exited cleanly (`exit code: 0`).
- **Live app verification:** Not yet verified in `pnpm app:dev` after the `BedrockContent.vue` and `ServerView.vue` edits.

## Key Changes (Uncommitted on top of `243e35c88`)
- Full `v0.25.0` package sync (`packages/ui/src`, `packages/api-client/src`, 51 `packages/assets` files, 5 merged barrels, npm deps installed via `pnpm add`, `installTooltipDirective`).
- Fixed `#8719` (`list_content.rs`), `#8717` (`content-tab/layout.vue`), `export_debug_info` / `cancel_debug_info_export`, 8 `anyhow::bail!` in `content_groups.rs`, `ModLoader::display_name` for `Bedrock`/`Horizon`.
- Restored `global.scss`, `omorphia.scss`, 5 `.scss` files, and dynamic `--color-brand-stroke` in `variables.scss` (restores all 16 accent colors).
- Added missing root providers (`provideInstanceCreation`, `provideInstanceLaunchState`, `provideSettingsActions`, `provideServerOnboardingFlow`, `provideServerInviteHandoff`), merged `creation-flow-context.ts`, fixed `page-header/index.vue` default prop, `NewModal.vue` opaque footer, `use-managed-content-policy.ts` (`isContentLocked`), `TabbedModal.vue` `Бета` badge color, `TabFrame.vue` overflow/pill, `FloatingActionBar.vue`/`ContentSelectionBar.vue` overlap, `instance-item.vue` accent colors, `terminal.ts` integer `cols`/`rows`, `download-manager-{bar,panel}.vue` badge highlight.
- Restored consistent Bedringh `HEAD` Skins stack (HD/animated skins, animated capes, Ears) and removed `<KeepAlive>` inside `<Suspense>` in `App.vue` (fixes stuck route transitions).
- **Latest fixes:**
  - `apps/app-frontend/src/pages/instance/BedrockContent.vue`: added missing required `managed: ref(null)`, `links.version: () => undefined`, and `persistKey` to `provideContentManager` (fixes `layout.vue:416:33` `Cannot read properties of undefined (reading 'value')` and upcoming `use-content-rows.ts:28` crash); replaced `props.instance?.path` with `instance.value?.path` in `toggleAddon`, `deleteAddon`, `installFromFile`.
  - `apps/app-frontend/src/pages/ServerView.vue`: migrated `provideContentManager` from obsolete pre-`0.25.0` shape to `v0.25.0` `ContentManagerContext` contract (using `server.value?.gameVersion`).
  - `packages/ui/src/components/base/buttons/ButtonFrame.vue` & `ButtonGroup.vue`: restored explicit `border: 1px solid var(--button-color, var(--surface-5))` on `.button-frame--outlined` (overwritten by `v0.25.0` sync with outer `box-shadow`) and `-1px` seam overlap for adjacent outlined buttons.
  - `packages/ui/src/layouts/shared/browse-tab/composables/use-browse-view-state.ts`: added `rawHits`, `setHitsOverride`, and `fetchRandomItem` (works with TanStack Query read-only `hits`).
  - `packages/ui/src/layouts/shared/browse-tab/components/BrowseToolbar.vue`: restored Random Project (dice) and Translate Page (`useSearchTranslation`) circular buttons next to `ToolbarTabs` (sized `standard` to fit cleanly next to tabs).
  - `apps/app-frontend/src/pages/project/Index.vue`: fixed undefined `messages.translateProject` → `messages.translatePage` on lines 147 and 152 (fixed server project page crash/freeze after clicking Random).
  - `packages/ui/src/components/base/tabs/TabFrame.vue`: moved left/right scroll chevrons out of overlay positioning into `shrink-0` flex buttons beside the scroll container so they never overlap tab text (`Ш>`).
  - `apps/app-frontend/src/components/ui/RouteErrorBoundary.vue` & `apps/app-frontend/src/App.vue`: wrapped `<RouterView>`/`<Suspense>` in an error boundary with `onErrorCaptured`, clean retry/home recovery, fresh `<Suspense>` remount via `:key="epoch"` on navigation after error, and a `#fallback` spinner for slow async pages.
  - `packages/ui/src/composables/i18n.ts`: guarded `formatMessage` against `undefined`/invalid descriptors so a missing key warns instead of crashing page render.

## Next Verifiable Step
1. Reload/test in `pnpm app:dev`:
   - Open `Bedrock 26.65 (2)` → Content tab: confirm no `layout.vue:416` error, addons list renders, toggle/delete/browse work, and switching to other tabs/instances succeeds.
   - Open a local server → Content tab: confirm `ServerView.vue` content tab loads without context errors.
   - Retry creating a `Horizon 26.3` instance without closing/restarting the launcher window during download (`caches\horizon\builds\nightly-2026-12-20-c666da0` is already on disk).
2. Follow-ups (not touched in this pass):
   - Legacy unrouted `apps/app-frontend/src/pages/instance/content/index.vue` still contains an old `provideContentManager` call at line 1807.
   - Translate remaining English `v0.25.0` labels in `ru-RU` (`Add content`, `Name`, `No grouping`, `Custom groups`, `Group`, `New instance`).
   - Optionally suppress `Game setting locales` warnings for Bedrock/Horizon instances lacking `options.txt`.
3. Release `v0.0.50` committed, tagged, and pushed to `origin` (`oskarlolpo/bedringh2`) to trigger GitHub Actions build + release.
