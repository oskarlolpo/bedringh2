<script setup>
import { BoxIcon, FolderOpenIcon, FolderSearchIcon, TrashIcon } from '@modrinth/assets'
import {
	ButtonStyled,
	defineMessages,
	injectNotificationManager,
	Slider,
	StyledInput,
	Toggle,
	useVIntl,
} from '@modrinth/ui'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

import ConfirmModalWrapper from '@/components/ui/modal/ConfirmModalWrapper.vue'
import { purge_cache_types } from '@/helpers/cache.js'
import { get, set } from '@/helpers/settings.ts'
import { showAppDbBackupsFolder } from '@/helpers/utils.js'
import { useTheming } from '@/store/state'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()
const themeStore = useTheming()
const settings = ref(await get())
const purgeCacheConfirmModal = ref(null)
const alwaysShowCopyDetailsFlag = 'always_show_copy_details'
const exportingDebugInfo = ref(false)
const exportedDebugPath = ref(null)
const debugExportProgress = ref(null)
let unlistenDebugProgress = null

onMounted(async () => {
	unlistenDebugProgress = await listen('debug_info_export_progress', (event) => {
		debugExportProgress.value = event.payload
	})
})

onBeforeUnmount(() => {
	unlistenDebugProgress?.()
})

async function handleExportDebugInfo() {
	if (exportingDebugInfo.value) return
	exportingDebugInfo.value = true
	exportedDebugPath.value = null
	debugExportProgress.value = null
	try {
		const path = await invoke('plugin:utils|export_debug_info', { exportId: 'settings' })
		if (path) {
			exportedDebugPath.value = path
		}
	} catch (err) {
		handleError(err)
	} finally {
		exportingDebugInfo.value = false
	}
}

async function handleCancelDebugExport() {
	try {
		await invoke('plugin:utils|cancel_debug_info_export', { exportId: 'settings' })
	} catch (err) {
		handleError(err)
	}
}

const messages = defineMessages({
	appDirectoryTitle: {
		id: 'app.settings.resource-management.app-directory.title',
		defaultMessage: 'App directory',
	},
	appDirectoryDescription: {
		id: 'app.settings.resource-management.app-directory.description',
		defaultMessage:
			'Where Bedringh stores instances and other files. Changes take effect after restarting the app.',
	},
	selectAppDirectory: {
		id: 'app.settings.resource-management.app-directory.select',
		defaultMessage: 'Select a new Bedringh directory',
	},
	browseAppDirectory: {
		id: 'app.settings.resource-management.app-directory.browse',
		defaultMessage: 'Browse for Bedringh directory',
	},
	appCacheTitle: {
		id: 'app.settings.resource-management.app-cache.title',
		defaultMessage: 'App cache',
	},
	purgeCache: {
		id: 'app.settings.resource-management.app-cache.purge',
		defaultMessage: 'Purge cache',
	},
	purgeCacheConfirmTitle: {
		id: 'app.settings.resource-management.app-cache.confirm.title',
		defaultMessage: 'Purge the app cache?',
	},
	purgeCacheConfirmDescription: {
		id: 'app.settings.resource-management.app-cache.confirm.description',
		defaultMessage: 'The app may load more slowly until the cache is rebuilt.',
	},
	appCacheDescription: {
		id: 'app.settings.resource-management.app-cache.description',
		defaultMessage:
			'Clear cached data and download it again from Modrinth. The app may load more slowly until the cache is rebuilt.',
	},
	maximumConcurrentDownloadsTitle: {
		id: 'app.settings.resource-management.maximum-concurrent-downloads.title',
		defaultMessage: 'Maximum concurrent downloads',
	},
	maximumConcurrentDownloadsDescription: {
		id: 'app.settings.resource-management.maximum-concurrent-downloads.description',
		defaultMessage:
			'Number of files the app can download at once. Lower this if downloads are unreliable on your connection. Requires an app restart.',
	},
	maximumConcurrentWritesTitle: {
		id: 'app.settings.resource-management.maximum-concurrent-writes.title',
		defaultMessage: 'Maximum concurrent writes',
	},
	maximumConcurrentWritesDescription: {
		id: 'app.settings.resource-management.maximum-concurrent-writes.description',
		defaultMessage:
			'Number of files the app can write to disk at once. Lower this if you frequently encounter I/O errors. Requires an app restart.',
	},
	alwaysShowCopyDetailsTitle: {
		id: 'app.settings.resource-management.always-show-copy-details.title',
		defaultMessage: 'Always show copy details',
	},
	alwaysShowCopyDetailsDescription: {
		id: 'app.settings.resource-management.always-show-copy-details.description',
		defaultMessage:
			'Show the Copy details action while an install is queued or running. It is always available for failed or interrupted installs.',
	},
	appDatabaseBackupsTitle: {
		id: 'app.settings.resource-management.app-database-backups.title',
		defaultMessage: 'App database backups',
	},
	openBackupsFolder: {
		id: 'app.settings.resource-management.app-database-backups.open-folder',
		defaultMessage: 'Open backups folder',
	},
	appDatabaseBackupsDescription: {
		id: 'app.settings.resource-management.app-database-backups.description',
		defaultMessage:
			'Backups of important app data are stored here in case you need to recover them later.',
	},
})

watch(
	settings,
	async () => {
		const setSettings = JSON.parse(JSON.stringify(settings.value))

		if (!setSettings.custom_dir) {
			setSettings.custom_dir = null
		}

		await set(setSettings)
	},
	{ deep: true },
)

async function purgeCache() {
	await purge_cache_types([
		'project',
		'project_v3',
		'version',
		'user',
		'team',
		'organization',
		'file',
		'loader_manifest',
		'minecraft_manifest',
		'categories',
		'report_types',
		'loaders',
		'game_versions',
		'donation_platforms',
		'file_hash',
		'file_update',
		'search_results',
		'search_results_v3',
	]).catch(handleError)
}

function handlePurgeCacheClick() {
	if (themeStore.getFeatureFlag('skip_non_essential_warnings')) {
		void purgeCache()
		return
	}

	purgeCacheConfirmModal.value?.show()
}

async function openDbBackupsFolder() {
	await showAppDbBackupsFolder().catch(handleError)
}

const copiedAppDir = ref(false)
const appDirValidationError = ref(null)

function normalizePath(p) {
	return String(p || '')
		.replace(/\\/g, '/')
		.replace(/\/+$/, '')
		.toLowerCase()
}

async function copyAppDirPath() {
	if (!settings.value?.custom_dir) return
	try {
		await navigator.clipboard.writeText(settings.value.custom_dir)
		copiedAppDir.value = true
		setTimeout(() => {
			copiedAppDir.value = false
		}, 1500)
	} catch {
		// ignore clipboard error
	}
}

async function findLauncherDir() {
	appDirValidationError.value = null
	const newDir = await open({
		multiple: false,
		directory: true,
		title: formatMessage(messages.selectAppDirectory),
	})

	if (newDir) {
		const currentNorm = normalizePath(settings.value.custom_dir)
		const targetNorm = normalizePath(newDir)
		if (currentNorm && targetNorm && currentNorm !== targetNorm) {
			if (targetNorm.startsWith(`${currentNorm}/`)) {
				appDirValidationError.value = 'Нельзя выбрать папку внутри текущей директории лаунчера.'
				return
			}
			if (currentNorm.startsWith(`${targetNorm}/`)) {
				appDirValidationError.value = 'Нельзя выбрать родительскую папку, содержащую текущую директорию лаунчера.'
				return
			}
		}
		if (/^[a-z]:$/i.test(targetNorm) || targetNorm === '') {
			appDirValidationError.value = 'Рекомендуется выбрать отдельную папку, а не корень диска.'
			return
		}
		settings.value.custom_dir = newDir
	}
}
</script>

<template>
	<div class="flex flex-col gap-6">
		<div class="flex flex-col gap-2.5">
			<div class="flex items-center justify-between gap-2">
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.appDirectoryTitle) }}
				</h2>
				<span v-if="copiedAppDir" class="text-xs font-medium text-green">Путь скопирован!</span>
			</div>
			<StyledInput
				id="appDir"
				v-model="settings.custom_dir"
				v-tooltip="copiedAppDir ? 'Скопировано!' : 'Копировать путь'"
				:icon="BoxIcon"
				type="text"
				wrapper-class="w-full cursor-pointer"
				@click="copyAppDirPath"
			>
				<template #right>
					<ButtonStyled circular>
						<button
							v-tooltip="formatMessage(messages.browseAppDirectory)"
							:aria-label="formatMessage(messages.browseAppDirectory)"
							class="ml-1.5"
							@click="findLauncherDir"
						>
							<FolderSearchIcon aria-hidden="true" />
						</button>
					</ButtonStyled>
				</template>
			</StyledInput>
			<p v-if="appDirValidationError" class="m-0 text-xs text-red-400">
				{{ appDirValidationError }}
			</p>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.appDirectoryDescription) }}
			</p>
		</div>

		<div class="flex items-center justify-between gap-4">
			<div>
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.alwaysShowCopyDetailsTitle) }}
				</h2>
				<p class="m-0 mt-1">
					{{ formatMessage(messages.alwaysShowCopyDetailsDescription) }}
				</p>
			</div>
			<Toggle
				id="always-show-copy-details"
				:model-value="themeStore.getFeatureFlag(alwaysShowCopyDetailsFlag)"
				@update:model-value="
					() => {
						const newValue = !themeStore.getFeatureFlag(alwaysShowCopyDetailsFlag)
						themeStore.featureFlags[alwaysShowCopyDetailsFlag] = newValue
						settings.feature_flags[alwaysShowCopyDetailsFlag] = newValue
					}
				"
			/>
		</div>

		<div class="flex flex-col gap-2.5">
			<ConfirmModalWrapper
				ref="purgeCacheConfirmModal"
				:title="formatMessage(messages.purgeCacheConfirmTitle)"
				:description="formatMessage(messages.purgeCacheConfirmDescription)"
				:has-to-type="false"
				:proceed-label="formatMessage(messages.purgeCache)"
				:show-ad-on-close="false"
				@proceed="purgeCache"
			/>
			<h2 class="m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.appCacheTitle) }}
			</h2>
			<button id="purge-cache" class="btn min-w-max" @click="handlePurgeCacheClick">
				<TrashIcon aria-hidden="true" />
				{{ formatMessage(messages.purgeCache) }}
			</button>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.appCacheDescription) }}
			</p>
		</div>

		<div class="flex flex-col gap-2.5">
			<h2 class="m-0 text-lg font-semibold text-contrast mt-4">
				{{ formatMessage(messages.maximumConcurrentDownloadsTitle) }}
			</h2>
			<Slider
				id="max-downloads"
				v-model="settings.max_concurrent_downloads"
				:min="1"
				:max="10"
				:step="1"
			/>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.maximumConcurrentDownloadsDescription) }}
			</p>
		</div>

		<div class="flex flex-col gap-2.5">
			<h2 class="mt-0 m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.maximumConcurrentWritesTitle) }}
			</h2>
			<Slider
				id="max-writes"
				v-model="settings.max_concurrent_writes"
				:min="1"
				:max="50"
				:step="1"
			/>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.maximumConcurrentWritesDescription) }}
			</p>
		</div>

		<div class="flex flex-col gap-2.5">
			<h2 class="mt-0 m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.appDatabaseBackupsTitle) }}
			</h2>
			<button id="open-db-backups-folder" class="btn min-w-max" @click="openDbBackupsFolder">
				<FolderOpenIcon aria-hidden="true" />
				{{ formatMessage(messages.openBackupsFolder) }}
			</button>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.appDatabaseBackupsDescription) }}
			</p>
		</div>

		<div class="flex flex-col gap-2.5">
			<h2 class="mt-0 m-0 text-lg font-semibold text-contrast">
				Диагностика (Debug info)
			</h2>
			<div class="flex flex-wrap items-center gap-2">
				<button
					id="export-debug-info"
					class="btn min-w-max"
					:disabled="exportingDebugInfo"
					@click="handleExportDebugInfo"
				>
					<BoxIcon aria-hidden="true" />
					{{ exportingDebugInfo ? 'Экспорт архива...' : 'Экспорт debug info (ZIP)' }}
				</button>
				<button
					v-if="exportingDebugInfo"
					class="btn btn-danger min-w-max"
					@click="handleCancelDebugExport"
				>
					Отмена
				</button>
			</div>
			<p v-if="exportedDebugPath" class="m-0 text-xs text-green break-all">
				Сохранено: {{ exportedDebugPath }}
			</p>
			<p class="m-0 leading-tight text-secondary">
				Собирает логи лаунчера, сборок, конфигурацию среды и обезличенный снапшот БД в ZIP (токены, IP и имя пользователя ОС автоматически скрываются).
			</p>
		</div>
	</div>
</template>
