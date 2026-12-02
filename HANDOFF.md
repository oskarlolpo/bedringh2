# HANDOFF.md — Bedringh

## Task Objective
1. Compare Bedringh base Modrinth App version (`0.17.3`) against upstream `modrinth/code` (`0.23.5`).
2. Fix Settings modal not opening after edits to `AppSettingsModal.vue`.
3. Fix Bedrock version `Combobox` dropdown not appearing inside `CreationFlowModal`.
4. Diagnose Bedrock (`26.65` / `1.26.70.24`) launch failure and add preflight diagnostics.

## Verified Facts
- Upstream `modrinth/code` latest release: `0.23.5` (`2026-11-24`), **39** `product: 'app'` changelog updates above `0.17.3` (`0.17.4`..`0.23.5` in upstream `packages/blog/changelog.ts`; `0.23.3` has no `app` changelog entry).
- Settings modal regression: `<AppSettingsModal ref="appSettingsModal" />` in `App.vue` was wrapped in `<Suspense>` with top-level `await` (`getVersion()`, `get()`), causing template `ref` loss on HMR / async setup.
- Combobox dropdown inside `CreationFlowModal`: `<NewModal>` teleports to `body` (`z-index: 121`+), while `#teleports` sat inside `#app` without its own stacking `z-index`, and `Combobox.vue` resolved `effectiveTriggerEl` via `(searchTriggerRef.value as { $el }).$el` without an `HTMLElement` / `containerRef` fallback.
- Bedrock `26.65` & `1.26.70.24` launch failure:
  - `bloader-*.log` completes cleanly (`BLoader v0.2.0 initialized`).
  - Win32 debug trace of `bedrock_26.65\Minecraft.Windows.exe` proved `XGameRuntimeInitialize` (`0x0007a82f` -> `0x0e93716c` -> `0x0e939990` / `xgameruntime.dll`) returns `HRESULT = 0x80040154` (`REGDB_E_CLASSNOTREG`), causing `sub_7a7e0` -> `wWinMain` to exit with `exit code: 0`.
  - Verified on host: `Microsoft.GamingServices` Appx package and `GamingServices` service are not installed (`Get-AppxPackage *Gaming*` and `Get-Service GamingServices*`).

## Files Changed
- `apps/app-frontend/src/components/ui/modal/AppSettingsModal.vue`: Removed top-level `await`; load OS info, app version, and settings safely in `onMounted` with `settingsLoaded` guard on settings persistence watch.
- `apps/app-frontend/src/App.vue`: Removed `<Suspense>` around `<AppSettingsModal ref="appSettingsModal" />` and added `class="relative z-[9999]"` to `<div id="teleports">`.
- `packages/ui/src/components/base/Combobox.vue`: Added `HTMLElement` check and `containerRef.value` fallback to `effectiveTriggerEl`.
- `packages/app-lib/src/api/bedrock_preflight.rs`: Added `is_gaming_services_installed()`.
- `packages/app-lib/src/launcher/bedrock.rs`: Added early GDK preflight check calling `is_gaming_services_installed()` with clear Russian error message (`0x80040154 REGDB_E_CLASSNOTREG`).
- `MODRINTH_UPSTREAM_DIFF_0.17.3_to_0.23.5.md`: Generated complete comparison report (`v0.17.3` base vs `v0.23.5` latest in `modrinth/code`), including all 39 changelog releases (`0.17.4`–`0.23.5`, plus empty `v0.23.3` GitHub release) and exact per-file `+added / -deleted / Δ` counts across all 4,392 changed files (`+566,550 / -154,445`).

## Build / Check Results
- `cargo check -p theseus`: exit `0`
- `pnpm --filter @modrinth/app-frontend test` (`vue-tsc --noEmit`): exit `0`
- `pnpm --filter @modrinth/app-frontend exec eslint src/components/ui/modal/AppSettingsModal.vue`: exit `0`
- `pnpm --filter @modrinth/ui exec eslint src/components/base/Combobox.vue`: exit `0` (14 pre-existing `vue/require-default-prop` warnings)
- `pnpm app:dev` (task-1075, spawned PID `10864` / Vite PID `15536` on port `1420` / cargo PID `17152`): runs on isolated Windows Desktop `exebox-YHLWBHF4UC62QONAZAFXIJH3HL` (`MainWindowHandle = 0` on user's main desktop).

## Next Verifiable Step
1. Wait for active `cargo` (`app:dev`) rebuild to finish, run `cargo check -p theseus`, and test Settings modal + Bedrock version Combobox in the running dev app.
2. Install `Microsoft.GamingServices` (`winget install 9MWPM2CQNLHN` or Settings → Bedrock → Download Gaming Services in Store) and re-test Bedrock `26.65` launch.
