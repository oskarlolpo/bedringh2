<script setup lang="ts">
import { RotateCounterClockwiseIcon } from '@modrinth/assets'
import {
	ButtonStyled,
	defineMessages,
	injectNotificationManager,
	StyledInput,
	useVIntl,
} from '@modrinth/ui'
import { computed, ref, watch } from 'vue'

import { edit } from '@/helpers/instance'
import { get } from '@/helpers/settings.ts'
import { injectInstanceSettings } from '@/providers/instance-settings'

import type { AppSettings, Hooks } from '../../../helpers/types'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()

const { instance } = injectInstanceSettings()

const globalSettings = (await get().catch(handleError)) as AppSettings

const hooks = ref<Hooks>({
	pre_launch: instance.value.hooks.pre_launch ?? globalSettings.hooks.pre_launch ?? '',
	wrapper: instance.value.hooks.wrapper ?? globalSettings.hooks.wrapper ?? '',
	post_exit: instance.value.hooks.post_exit ?? globalSettings.hooks.post_exit ?? '',
})

const isPreLaunchModified = computed(
	() => (hooks.value.pre_launch ?? '') !== (globalSettings.hooks.pre_launch ?? ''),
)
const isWrapperModified = computed(
	() => (hooks.value.wrapper ?? '') !== (globalSettings.hooks.wrapper ?? ''),
)
const isPostExitModified = computed(
	() => (hooks.value.post_exit ?? '') !== (globalSettings.hooks.post_exit ?? ''),
)

const editInstanceObject = computed(() => {
	return {
		hooks: {
			pre_launch: isPreLaunchModified.value ? hooks.value.pre_launch || null : null,
			wrapper: isWrapperModified.value ? hooks.value.wrapper || null : null,
			post_exit: isPostExitModified.value ? hooks.value.post_exit || null : null,
		} as Hooks,
	}
})

watch(
	hooks,
	async () => {
		await edit(instance.value.id, editInstanceObject.value)
	},
	{ deep: true },
)

const messages = defineMessages({
	hooks: {
		id: 'instance.settings.tabs.hooks.title',
		defaultMessage: 'Game launch hooks',
	},
	hooksDescription: {
		id: 'instance.settings.tabs.hooks.description',
		defaultMessage:
			'Hooks allow advanced users to run certain system commands before and after launching the game.',
	},
	preLaunch: {
		id: 'instance.settings.tabs.hooks.pre-launch',
		defaultMessage: 'Pre-launch',
	},
	preLaunchDescription: {
		id: 'instance.settings.tabs.hooks.pre-launch.description',
		defaultMessage: 'Ran before the instance is launched.',
	},
	preLaunchEnter: {
		id: 'instance.settings.tabs.hooks.pre-launch.enter',
		defaultMessage: 'Enter pre-launch command...',
	},
	wrapper: {
		id: 'instance.settings.tabs.hooks.wrapper',
		defaultMessage: 'Wrapper',
	},
	wrapperDescription: {
		id: 'instance.settings.tabs.hooks.wrapper.description',
		defaultMessage: 'Wrapper command for launching Minecraft.',
	},
	wrapperEnter: {
		id: 'instance.settings.tabs.hooks.wrapper.enter',
		defaultMessage: 'Enter wrapper command...',
	},
	postExit: {
		id: 'instance.settings.tabs.hooks.post-exit',
		defaultMessage: 'Post-exit',
	},
	postExitDescription: {
		id: 'instance.settings.tabs.hooks.post-exit.description',
		defaultMessage: 'Ran after the game closes.',
	},
	postExitEnter: {
		id: 'instance.settings.tabs.hooks.post-exit.enter',
		defaultMessage: 'Enter post-exit command...',
	},
})
</script>

<template>
	<div>
		<h2 class="m-0 text-lg font-semibold text-contrast">
			{{ formatMessage(messages.hooks) }}
		</h2>
		<p class="m-0 mt-1">
			{{ formatMessage(messages.hooksDescription) }}
		</p>

		<div class="mt-6 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.preLaunch) }}
			</h2>
			<ButtonStyled v-if="isPreLaunchModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="hooks.pre_launch = globalSettings.hooks.pre_launch ?? ''"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<StyledInput
			id="pre-launch"
			v-model="hooks.pre_launch"
			autocomplete="off"
			:placeholder="formatMessage(messages.preLaunchEnter)"
			wrapper-class="w-full my-2.5"
		/>
		<p class="m-0">
			{{ formatMessage(messages.preLaunchDescription) }}
		</p>

		<div class="mt-6 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.wrapper) }}
			</h2>
			<ButtonStyled v-if="isWrapperModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="hooks.wrapper = globalSettings.hooks.wrapper ?? ''"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<StyledInput
			id="wrapper"
			v-model="hooks.wrapper"
			autocomplete="off"
			:placeholder="formatMessage(messages.wrapperEnter)"
			wrapper-class="w-full my-2.5"
		/>
		<p class="m-0">
			{{ formatMessage(messages.wrapperDescription) }}
		</p>

		<div class="mt-6 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.postExit) }}
			</h2>
			<ButtonStyled v-if="isPostExitModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="hooks.post_exit = globalSettings.hooks.post_exit ?? ''"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<StyledInput
			id="post-exit"
			v-model="hooks.post_exit"
			autocomplete="off"
			:placeholder="formatMessage(messages.postExitEnter)"
			wrapper-class="w-full my-2.5"
		/>
		<p class="m-0">
			{{ formatMessage(messages.postExitDescription) }}
		</p>
	</div>
</template>
