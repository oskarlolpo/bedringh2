<script setup lang="ts">
import {
	AppearanceSettingsLayout,
	Combobox,
	injectAuth,
	injectNotificationManager,
	injectUserPreferences,
	provideAppearanceSettings,
	Toggle,
} from '@modrinth/ui'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { platform } from '@tauri-apps/plugin-os'
import { watchDebounced } from '@vueuse/core'
import { computed, ref } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { type ColorTheme, type DarkTheme, isDarkTheme, useTheme } from '@/composables/use-theme.ts'
import { type AppSettings, appSettingsKeys, get, set } from '@/helpers/settings.ts'
import { useTheming } from '@/store/theme'

const theme = useTheme()
const themeStore = useTheming()
const appSettings = useAppSettings()
const auth = injectAuth()
const { handleError } = injectNotificationManager()
const { updatePreferences } = injectUserPreferences()
const queryClient = useQueryClient()
const os = platform()

type AppearanceSettingKey =
	| 'theme'
	| 'sync_theme_across_devices'
	| 'advanced_rendering'
	| 'app_zoom'
	| 'native_decorations'

type AppearanceSettings = Pick<AppSettings, AppearanceSettingKey>

function readAppearanceSettings(): AppearanceSettings {
	return {
		theme: theme.preferred,
		sync_theme_across_devices: theme.syncAcrossDevices,
		advanced_rendering: theme.advancedRendering,
		app_zoom: appSettings.appZoom,
		native_decorations: appSettings.nativeDecorations,
	}
}

function applyAppearanceSettings(value: AppearanceSettings, preferredDark?: DarkTheme): void {
	if (preferredDark) {
		theme.preferredDark = preferredDark
	} else if (isDarkTheme(value.theme)) {
		theme.preferredDark = value.theme
	}
	theme.preferred = value.theme
	theme.syncAcrossDevices = value.sync_theme_across_devices
	theme.advancedRendering = value.advanced_rendering
	appSettings.appZoom = value.app_zoom
	appSettings.nativeDecorations = value.native_decorations
}

const settingsMutation = useMutation({
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	networkMode: 'always',
	mutationFn: async (patch: Partial<AppearanceSettings>) => {
		await set({ ...(await get()), ...patch })
	},
	onMutate: async (patch) => {
		const previousAppearance = readAppearanceSettings()
		const previousPreferredDark = theme.preferredDark
		applyAppearanceSettings({ ...previousAppearance, ...patch })

		await queryClient.cancelQueries({ queryKey: appSettingsKeys.all })
		const previousSettings = queryClient.getQueryData<AppSettings>(appSettingsKeys.all)
		if (previousSettings) {
			queryClient.setQueryData(appSettingsKeys.all, { ...previousSettings, ...patch })
		}

		return { previousAppearance, previousPreferredDark, previousSettings }
	},
	onError: (error, _patch, context) => {
		if (context) {
			applyAppearanceSettings(context.previousAppearance, context.previousPreferredDark)
			if (context.previousSettings) {
				queryClient.setQueryData(appSettingsKeys.all, context.previousSettings)
			}
		}
		handleError(error)
	},
	onSettled: async () => {
		if (queryClient.isMutating({ mutationKey: appSettingsKeys.update }) === 1) {
			await queryClient.invalidateQueries({ queryKey: appSettingsKeys.all })
		}
	},
})

const zoom = ref(appSettings.appZoom)
watchDebounced(zoom, (value) => settingsMutation.mutate({ app_zoom: value }), { debounce: 1000 })

const themeOptions = computed(() =>
	theme.options.filter(
		(option) => option !== 'retro' || appSettings.devMode || theme.preferred === 'retro',
	),
)

const preferredDarkTheme = computed(() => theme.preferredDark)

function setTheme(value: ColorTheme): Promise<void> {
	return settingsMutation.mutateAsync({ theme: value })
}

function setSyncAcrossDevices(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ sync_theme_across_devices: enabled })
}

function setAdvancedRendering(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ advanced_rendering: enabled })
}

function setNativeDecorations(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ native_decorations: enabled })
}

provideAppearanceSettings({
	theme: {
		current: computed(() => theme.preferred),
		options: themeOptions,
		system: computed(() => (theme.native === 'light' ? 'light' : preferredDarkTheme.value)),
		preferredDark: preferredDarkTheme,
		set: setTheme,
		syncAcrossDevices: {
			value: computed(() => theme.syncAcrossDevices),
			set: setSyncAcrossDevices,
		},
		syncDisabled: computed(() => !auth.user.value),
	},
	zoom: {
		value: zoom,
		set: (value) => {
			zoom.value = value
		},
		enabled: computed(() => appSettings.getFeatureFlag('app_zoom')),
	},
	advancedRendering: {
		value: computed(() => theme.advancedRendering),
		set: setAdvancedRendering,
	},
	nativeDecorations:
		os !== 'macos'
			? {
					value: computed(() => appSettings.nativeDecorations),
					set: setNativeDecorations,
				}
			: undefined,
	updatePreferences,
})

const accentColor = ref(localStorage.getItem('accent_color') || 'green')

const accentColorOptions = [
	{ value: 'green', label: 'Изумрудный', hex: '#1bd96a' },
	{ value: 'teal', label: 'Морская волна', hex: '#14b8a6' },
	{ value: 'cyan', label: 'Бирюзовый', hex: '#06b6d4' },
	{ value: 'sky', label: 'Небесный', hex: '#0ea5e9' },
	{ value: 'blue', label: 'Синий', hex: '#2979ff' },
	{ value: 'indigo', label: 'Индиго', hex: '#6366f1' },
	{ value: 'violet', label: 'Аметист', hex: '#8b5cf6' },
	{ value: 'purple', label: 'Фиолетовый', hex: '#9c40ff' },
	{ value: 'fuchsia', label: 'Фуксия', hex: '#d946ef' },
	{ value: 'pink', label: 'Розовый', hex: '#ec4899' },
	{ value: 'rose', label: 'Алая роза', hex: '#f43f5e' },
	{ value: 'red', label: 'Красный', hex: '#ff2a55' },
	{ value: 'orange', label: 'Оранжевый', hex: '#ff7a1a' },
	{ value: 'amber', label: 'Янтарный', hex: '#f59e0b' },
	{ value: 'yellow', label: 'Золотой', hex: '#eab308' },
	{ value: 'lime', label: 'Лаймовый', hex: '#84cc16' },
]

const accentColorDisplay = computed(() => {
	const opt = accentColorOptions.find((o) => o.value === accentColor.value)
	return opt ? opt.label : 'Изумрудный'
})

function setAccentColor(val: string) {
	accentColor.value = val
	localStorage.setItem('accent_color', val)
	for (const opt of accentColorOptions) {
		document.documentElement.classList.remove('theme-' + opt.value)
	}
	document.documentElement.classList.add('theme-' + val)
}

function toggleChibi(val: boolean) {
	themeStore.setChibiEnabled(val)
}
</script>

<template>
	<AppearanceSettingsLayout />

	<div class="mt-6 flex flex-col gap-4 border-0 border-t-[1px] border-solid border-surface-4 pt-6">
		<div class="flex items-center justify-between">
			<div>
				<h2 class="m-0 text-lg font-semibold text-contrast">
					Акцентный цвет
				</h2>
				<p class="m-0 mt-1 text-secondary">Выберите желаемый оттенок акцентов и подсветки для интерфейса лаунчера.</p>
			</div>
			<Combobox
				id="accent-color"
				:model-value="accentColor"
				name="Accent color dropdown"
				class="max-w-44"
				:options="accentColorOptions"
				:display-value="accentColorDisplay"
				@update:model-value="setAccentColor"
			/>
		</div>

		<div class="flex flex-wrap items-center gap-2 pt-1">
			<button
				v-for="opt in accentColorOptions"
				:key="opt.value"
				type="button"
				:title="opt.label"
				class="relative flex size-8 items-center justify-center rounded-full transition-all duration-150 hover:scale-110 focus:outline-none border border-solid border-white/20 cursor-pointer"
				:class="{ 'ring-2 ring-contrast ring-offset-2 ring-offset-[--color-bg] scale-105': accentColor === opt.value }"
				:style="{ backgroundColor: opt.hex }"
				@click="setAccentColor(opt.value)"
			>
				<span
					v-if="accentColor === opt.value"
					class="size-2 rounded-full bg-white shadow-sm"
				></span>
			</button>
		</div>
	</div>

	<div class="mt-6 flex items-center justify-between border-0 border-t-[1px] border-solid border-surface-4 pt-6">
		<div>
			<h2 class="m-0 text-lg font-semibold text-contrast">
				Персонаж-чибик
			</h2>
			<p class="m-0 mt-1 text-secondary">
				Отображать интерактивную чиби-модель вашего персонажа с активным скином в правом нижнем углу боковой панели.
			</p>
		</div>
		<Toggle
			id="chibi-avatar-toggle"
			:model-value="themeStore.chibiEnabled"
			@update:model-value="toggleChibi"
		/>
	</div>
</template>
