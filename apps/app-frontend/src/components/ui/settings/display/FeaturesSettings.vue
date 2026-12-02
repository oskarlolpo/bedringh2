<script setup lang="ts">
import { injectNotificationManager, Toggle } from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'
import { onMounted, reactive, ref } from 'vue'

import {
	DEFAULT_FEATURE_FLAGS,
	type FeatureFlag,
	useAppSettings,
} from '@/composables/use-app-settings.ts'
import { get_global_synced_options, set_global_synced_option } from '@/helpers/instance.ts'
import { type AppSettings, get, set } from '@/helpers/settings.ts'

const appSettings = useAppSettings()
const { handleError } = injectNotificationManager()
const queryClient = useQueryClient()

const showJumpInFlag: FeatureFlag = 'worlds_in_home'

const loadError = ref<string | null>(null)
const latestSettings = ref<AppSettings | null>(null)

const form = reactive({
	syncFeaturesAcrossDevices: true,
	showWorldsTab: appSettings.showWorldsTabInInstances,
	showFilesTab: appSettings.showFilesTabInInstances,
	showScreenshotsTab: appSettings.showScreenshotsTabInInstances,
	showAllScreenshots: false,
	showSkinSelector: appSettings.showSkinSelectorInSidebar,
	showJumpIn: appSettings.featureFlags[showJumpInFlag] ?? DEFAULT_FEATURE_FLAGS[showJumpInFlag],
})

async function loadInitialState() {
	loadError.value = null
	try {
		const loadedSettings = await get()
		latestSettings.value = loadedSettings
		form.syncFeaturesAcrossDevices = loadedSettings.sync_features_across_devices ?? true
		form.showWorldsTab = loadedSettings.show_worlds_tab_in_instances ?? true
		form.showFilesTab = loadedSettings.show_files_tab_in_instances ?? true
		form.showScreenshotsTab = loadedSettings.show_screenshots_tab_in_instances ?? true
		form.showSkinSelector = loadedSettings.show_skin_selector_in_sidebar ?? true
		form.showJumpIn =
			loadedSettings.feature_flags?.[showJumpInFlag] ?? DEFAULT_FEATURE_FLAGS[showJumpInFlag]
	} catch (err) {
		loadError.value = String(err)
		handleError(err)
	}

	try {
		const cachedGlobal = queryClient.getQueryData<{ screenshots?: boolean }>([
			'global-synced-options',
		])
		if (typeof cachedGlobal?.screenshots === 'boolean') {
			form.showAllScreenshots = cachedGlobal.screenshots
		}
		const globalOptions = await get_global_synced_options()
		form.showAllScreenshots = globalOptions.screenshots ?? false
		queryClient.setQueryData(['global-synced-options'], globalOptions)
	} catch (err) {
		console.warn('Failed to load global synced options:', err)
	}
}

onMounted(() => {
	void loadInitialState()
})

async function saveAppSettings() {
	try {
		const base = latestSettings.value ?? (await get())
		const payload: AppSettings = {
			...base,
			sync_features_across_devices: form.syncFeaturesAcrossDevices,
			show_worlds_tab_in_instances: form.showWorldsTab,
			show_files_tab_in_instances: form.showFilesTab,
			show_screenshots_tab_in_instances: form.showScreenshotsTab,
			show_skin_selector_in_sidebar: form.showSkinSelector,
			feature_flags: {
				...base.feature_flags,
				[showJumpInFlag]: form.showJumpIn,
			},
		}
		await set(payload)
		latestSettings.value = payload
		appSettings.showWorldsTabInInstances = payload.show_worlds_tab_in_instances
		appSettings.showFilesTabInInstances = payload.show_files_tab_in_instances
		appSettings.showScreenshotsTabInInstances = payload.show_screenshots_tab_in_instances
		appSettings.showSkinSelectorInSidebar = payload.show_skin_selector_in_sidebar
		appSettings.featureFlags[showJumpInFlag] = form.showJumpIn
	} catch (err) {
		handleError(err)
	}
}

async function updateShowAllScreenshots(enabled: boolean) {
	form.showAllScreenshots = enabled
	try {
		const updated = await set_global_synced_option('screenshots', enabled)
		queryClient.setQueryData(['global-synced-options'], updated)
		await queryClient.invalidateQueries({ queryKey: ['global-synced-options'] })
	} catch (err) {
		handleError(err)
	}
}
</script>

<template>
	<div class="flex flex-col gap-6">
		<div v-if="loadError" class="rounded-xl bg-red-500/10 p-3 text-xs text-red-400">
			{{ loadError }}
		</div>

		<div class="flex items-center justify-between gap-4">
			<div>
				<h2 class="m-0 text-base font-semibold text-contrast">
					Синхронизировать настройки между устройствами
				</h2>
				<p class="m-0 mt-1 text-sm leading-tight text-secondary">
					Используйте эти настройки везде, где вы вошли в систему. Отключите эту опцию, чтобы сохранить отдельные настройки на этом устройстве.
				</p>
			</div>
			<Toggle
				id="features-sync-across-devices"
				:model-value="form.syncFeaturesAcrossDevices"
				@update:model-value="
					(val) => {
						form.syncFeaturesAcrossDevices = val
						void saveAppSettings()
					}
				"
			/>
		</div>

		<div class="h-[1px] w-full bg-surface-5" />

		<div class="flex flex-col gap-3">
			<h2 class="m-0 text-lg font-semibold text-contrast">Сборки</h2>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-medium text-primary">
						Показывать вкладку миров в сборках
					</h3>
				</div>
				<Toggle
					id="features-show-worlds-tab"
					:model-value="form.showWorldsTab"
					@update:model-value="
						(val) => {
							form.showWorldsTab = val
							void saveAppSettings()
						}
					"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-medium text-primary">
						Показывать вкладку файлов в сборках
					</h3>
				</div>
				<Toggle
					id="features-show-files-tab"
					:model-value="form.showFilesTab"
					@update:model-value="
						(val) => {
							form.showFilesTab = val
							void saveAppSettings()
						}
					"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-medium text-primary">
						Показывать вкладку скриншотов в сборках
					</h3>
				</div>
				<Toggle
					id="features-show-screenshots-tab"
					:model-value="form.showScreenshotsTab"
					@update:model-value="
						(val) => {
							form.showScreenshotsTab = val
							void saveAppSettings()
						}
					"
				/>
			</div>
		</div>

		<div class="h-[1px] w-full bg-surface-5" />

		<div class="flex flex-col gap-3">
			<h2 class="m-0 text-lg font-semibold text-contrast">Боковая панель</h2>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-medium text-primary">
						Показать все скриншоты в боковой панели
					</h3>
					<p class="m-0 mt-1 text-sm leading-tight text-secondary">
						Показывает кнопку на левой части панели для просмотра скриншотов всех ваших сборок.
					</p>
				</div>
				<Toggle
					id="features-show-all-screenshots"
					:model-value="form.showAllScreenshots"
					@update:model-value="updateShowAllScreenshots"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-medium text-primary">
						Выбор персонажа в боковой панели
					</h3>
					<p class="m-0 mt-1 text-sm leading-tight text-secondary">
						Показывать кнопку на левой боковой панели для открытия выбора скина.
					</p>
				</div>
				<Toggle
					id="features-show-skin-selector"
					:model-value="form.showSkinSelector"
					@update:model-value="
						(val) => {
							form.showSkinSelector = val
							void saveAppSettings()
						}
					"
				/>
			</div>
		</div>

		<div class="h-[1px] w-full bg-surface-5" />

		<div class="flex flex-col gap-3">
			<h2 class="m-0 text-lg font-semibold text-contrast">Главная страница</h2>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-medium text-primary">
						Показывать раздел «Продолжить» (Jump in)
					</h3>
					<p class="m-0 mt-1 text-sm leading-tight text-secondary">
						Показывает недавно запущенные миры и сборки в верхней части главной страницы.
					</p>
				</div>
				<Toggle
					id="features-show-jump-in"
					:model-value="form.showJumpIn"
					@update:model-value="
						(val) => {
							form.showJumpIn = val
							void saveAppSettings()
						}
					"
				/>
			</div>
		</div>
	</div>
</template>
