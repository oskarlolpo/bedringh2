<script setup lang="ts">
import { PaletteIcon } from '@modrinth/assets'
import {
	commonMessages,
	defineMessages,
	injectNotificationManager,
	Slider,
	Toggle,
	useVIntl,
} from '@modrinth/ui'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'

import AstralRinthSettingsPage from '@/components/ui/settings/astralrinth/AstralRinthSettingsPage.vue'
import { GLASS_LEVEL_OPTIONS, type GlassLevel, useTheme } from '@/composables/use-theme.ts'
import { type AppSettings, appSettingsKeys, get, set } from '@/helpers/settings.ts'

const theme = useTheme()
const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const queryClient = useQueryClient()

const messages = defineMessages({
	pageTitle: {
		id: 'astralrinth.app.settings.visual.title',
		defaultMessage: 'Liquid Glass',
	},
	pageDescription: {
		id: 'astralrinth.app.settings.visual.description',
		defaultMessage:
			'Customize translucent acrylic and Liquid Glass visual effects without changing the selected theme.',
	},
	liquidGlassTitle: {
		id: 'astralrinth.app.settings.visual.liquid-glass.title',
		defaultMessage: 'Liquid Glass',
	},
	liquidGlassDescription: {
		id: 'astralrinth.app.settings.visual.liquid-glass.description',
		defaultMessage:
			'Use translucent surfaces, blur, and layered depth across the app. Turn this off if the effects impact performance or readability.',
	},
	glassLevelTitle: {
		id: 'astralrinth.app.settings.visual.glass-level.title',
		defaultMessage: 'Glass level',
	},
	matte: {
		id: 'astralrinth.app.settings.visual.glass-level.matte',
		defaultMessage: 'Matte',
	},
	standard: {
		id: 'astralrinth.app.settings.visual.glass-level.standard',
		defaultMessage: 'Standard',
	},
	transparent: {
		id: 'astralrinth.app.settings.visual.glass-level.transparent',
		defaultMessage: 'Transparent',
	},
	note: {
		id: 'astralrinth.app.settings.visual.note',
		defaultMessage:
			'Liquid Glass is a visual override. Your selected color theme and all app interactions remain unchanged.',
	},
})

const liquidGlassMutation = useMutation({
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	networkMode: 'always',
	mutationFn: async (enabled: boolean) => {
		const settings = await get()
		await set({ ...settings, advanced_rendering: enabled })
	},
	onMutate: async (enabled: boolean) => {
		const previous = theme.advancedRendering
		theme.advancedRendering = enabled
		await queryClient.cancelQueries({ queryKey: appSettingsKeys.all })
		const previousSettings = queryClient.getQueryData<AppSettings>(appSettingsKeys.all)
		if (previousSettings) {
			queryClient.setQueryData(appSettingsKeys.all, {
				...previousSettings,
				advanced_rendering: enabled,
			})
		}
		return { previous, previousSettings }
	},
	onError: (error, _enabled, context) => {
		if (context) {
			theme.advancedRendering = context.previous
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

const glassLevelPosition = computed({
	get: () => GLASS_LEVEL_OPTIONS.indexOf(theme.glassLevel),
	set: (position: number) => {
		theme.glassLevel = GLASS_LEVEL_OPTIONS[position] ?? 'standard'
	},
})

const glassLevelLabel = computed(
	() => `${formatMessage(messages.glassLevelTitle)}: ${formatMessage(messages[theme.glassLevel])}`,
)
</script>

<template>
	<AstralRinthSettingsPage
		:title="formatMessage(messages.pageTitle)"
		:description="formatMessage(messages.pageDescription)"
	>
		<section
			class="glass-surface glass-surface--strong rounded-2xl border border-solid border-surface-5 bg-surface-3 p-5"
		>
			<div class="flex items-start gap-3">
				<div
					class="flex size-10 shrink-0 items-center justify-center rounded-xl bg-brand-highlight text-brand"
				>
					<PaletteIcon class="size-5" />
				</div>
				<div>
					<div class="flex flex-wrap items-center gap-2">
						<h2 class="m-0 text-lg font-semibold text-contrast">
							{{ formatMessage(messages.liquidGlassTitle) }}
						</h2>
						<span
							class="shrink-0 rounded-full bg-brand-highlight px-1.5 py-0.5 text-xs font-bold text-brand-green"
						>
							{{ formatMessage(commonMessages.beta) }}
						</span>
					</div>
					<p class="m-0 mt-1 text-sm text-secondary">
						{{ formatMessage(messages.liquidGlassDescription) }}
					</p>
				</div>
			</div>

			<div class="mt-5 flex items-center justify-between gap-4">
				<p class="m-0 text-sm text-secondary">{{ formatMessage(messages.note) }}</p>
				<Toggle
					id="bedringh-liquid-glass"
					:model-value="theme.advancedRendering"
					:disabled="liquidGlassMutation.isPending.value"
					:aria-label="formatMessage(messages.liquidGlassTitle)"
					@update:model-value="liquidGlassMutation.mutate(Boolean($event))"
				/>
			</div>
			<div class="mt-5 flex flex-col gap-2">
				<span class="text-sm font-semibold text-contrast">
					{{ formatMessage(messages.glassLevelTitle) }}
				</span>
				<Slider
					v-model="glassLevelPosition"
					class="glass-level-slider"
					:min="0"
					:max="GLASS_LEVEL_OPTIONS.length - 1"
					:step="1"
					:disabled="!theme.advancedRendering"
					:aria-label="glassLevelLabel"
				/>
				<div class="grid grid-cols-3 gap-2 text-sm text-secondary">
					<span
						v-for="(level, index) in GLASS_LEVEL_OPTIONS"
						:key="level"
						:class="{
							'font-semibold text-contrast': theme.glassLevel === level,
							'text-center': index === 1,
							'text-right': index === 2,
						}"
					>
						{{ formatMessage(messages[level]) }}
					</span>
				</div>
			</div>
		</section>
	</AstralRinthSettingsPage>
</template>

<style lang="scss" scoped>
.glass-level-slider.glass-level-slider {
	:deep(> span),
	:deep(.slider-value) {
		display: none;
	}

	:deep(.slider) {
		background: transparent !important;
		border: 0;
		box-shadow: none;
		-webkit-backdrop-filter: none;
		backdrop-filter: none;

		&::-webkit-slider-thumb {
			background: transparent;
			border: 0;
			box-shadow: none;
			-webkit-backdrop-filter: none;
			backdrop-filter: none;
		}

		&::-moz-range-thumb {
			background: transparent;
			border: 0;
			box-shadow: none;
			-webkit-backdrop-filter: none;
			backdrop-filter: none;
		}
	}

	:deep(.slider-track) {
		height: 4px;
		border: 0;
		background: var(--surface-5);
		box-shadow: none;
		-webkit-backdrop-filter: none;
		backdrop-filter: none;
	}

	:deep(.filled-slider-track) {
		background: var(--color-brand);
		box-shadow: none;
	}

	:deep(.slider-thumb) {
		top: -6px;
		right: -8px;
		width: 16px;
		height: 16px;
		border: 0;
		background: var(--color-brand);
		box-shadow: none;
		-webkit-backdrop-filter: none;
		backdrop-filter: none;
	}
}
</style>
