<script setup lang="ts">
import {
	AppearanceSettingsLayout,
	injectAuth,
	injectNotificationManager,
	injectUserPreferences,
	provideAppearanceSettings,
} from '@modrinth/ui'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { platform } from '@tauri-apps/plugin-os'
import { computed } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import {
	ACCENT_COLOR_PRESETS,
	type ColorTheme,
	type DarkTheme,
	isDarkTheme,
	useTheme,
} from '@/composables/use-theme.ts'
import { type AppSettings, appSettingsKeys, get, set } from '@/helpers/settings.ts'

const theme = useTheme()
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
	| 'native_decorations'

type AppearanceSettings = Pick<AppSettings, AppearanceSettingKey>

function readAppearanceSettings(): AppearanceSettings {
	return {
		theme: theme.preferred,
		sync_theme_across_devices: theme.syncAcrossDevices,
		advanced_rendering: theme.advancedRendering,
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
</script>

<template>
	<div class="flex flex-col gap-6">
		<AppearanceSettingsLayout />

		<section class="border-0 border-t border-solid border-divider pt-6">
			<div class="flex flex-wrap items-center justify-between gap-4">
				<div>
					<h2 class="m-0 text-lg font-semibold text-contrast">Акцентный цвет</h2>
					<p class="m-0 mt-1 text-sm text-secondary">
						Выберите основной акцентный цвет интерфейса лаунчера.
					</p>
				</div>
				<div class="flex flex-wrap items-center gap-2">
					<button
						v-for="preset in ACCENT_COLOR_PRESETS"
						:key="preset.id"
						type="button"
						:title="preset.label"
						class="size-7 rounded-full border-2 border-solid cursor-pointer transition-transform hover:scale-110"
						:class="
							theme.accentColor.toLowerCase() === preset.hex.toLowerCase()
								? 'border-contrast scale-110'
								: 'border-transparent'
						"
						:style="{ backgroundColor: preset.hex }"
						@click="theme.accentColor = preset.hex"
					/>
					<label
						class="flex items-center gap-1.5 rounded-xl border border-solid border-surface-5 bg-surface-3 px-2.5 py-1 text-xs font-medium text-contrast cursor-pointer"
					>
						<input
							type="color"
							:value="theme.accentColor"
							class="size-4 border-0 bg-transparent p-0 cursor-pointer"
							@input="theme.accentColor = ($event.target as HTMLInputElement).value"
						/>
						<span>Свой</span>
					</label>
				</div>
			</div>
		</section>
	</div>
</template>
