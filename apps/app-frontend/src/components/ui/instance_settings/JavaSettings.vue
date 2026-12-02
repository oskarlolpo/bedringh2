<script setup lang="ts">
import {
	CheckCircleIcon,
	CoffeeIcon,
	FolderSearchIcon,
	RefreshCwIcon,
	RotateCounterClockwiseIcon,
	SearchIcon,
	SpinnerIcon,
	XCircleIcon,
} from '@modrinth/assets'
import {
	ButtonStyled,
	defineMessages,
	injectNotificationManager,
	Slider,
	StyledInput,
	useVIntl,
} from '@modrinth/ui'
import { open } from '@tauri-apps/plugin-dialog'
import { computed, readonly, ref, watch } from 'vue'

import JavaDetectionModal from '@/components/ui/JavaDetectionModal.vue'
import useJavaTest from '@/composables/useJavaTest'
import useMemorySlider from '@/composables/useMemorySlider'
import { edit, get_optimal_jre_key } from '@/helpers/instance'
import { get } from '@/helpers/settings.ts'
import { injectInstanceSettings } from '@/providers/instance-settings'

import type { AppSettings } from '../../../helpers/types'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()

const { instance } = injectInstanceSettings()

const globalSettings = (await get().catch(handleError)) as unknown as AppSettings

const optimalJava = readonly(await get_optimal_jre_key(instance.value.id).catch(handleError))

const javaPath = ref(instance.value.java_path ?? optimalJava?.path ?? '')
const defaultJavaPath = computed(() => optimalJava?.path ?? '')
const isJavaPathModified = computed(
	() => !!javaPath.value && javaPath.value !== defaultJavaPath.value,
)

const activePath = computed(() => javaPath.value || defaultJavaPath.value)

const { testingJava, javaTestResult, testJavaInstallationDebounced, testJavaInstallation } =
	useJavaTest()

const hoveringTest = ref(false)
const copiedPath = ref(false)
let hasInitialized = false

watch(
	activePath,
	(newPath) => {
		if (newPath && optimalJava?.parsed_version) {
			if (!hasInitialized) {
				testJavaInstallation(newPath, optimalJava?.parsed_version, false)
				hasInitialized = true
			} else {
				testJavaInstallationDebounced(newPath, optimalJava?.parsed_version)
			}
		}
	},
	{ immediate: true },
)

async function copyJavaPath() {
	if (!activePath.value) return
	try {
		await navigator.clipboard.writeText(activePath.value)
		copiedPath.value = true
		setTimeout(() => {
			copiedPath.value = false
		}, 1500)
	} catch {
		// ignore clipboard error
	}
}

const javaDetectionModal = ref<{ show: (version: number, current: object) => void } | null>(null)

async function handleBrowseJava() {
	const result = await open({ multiple: false })
	if (result) {
		javaPath.value = result
	}
}

function handleDetectJava() {
	javaDetectionModal.value?.show(optimalJava?.parsed_version, { path: javaPath.value })
}

const defaultArgsStr = computed(() => (globalSettings.extra_launch_args ?? []).join(' '))
const javaArgs = ref(
	(instance.value.extra_launch_args ?? globalSettings.extra_launch_args ?? []).join(' '),
)
const isJavaArgsModified = computed(() => javaArgs.value.trim() !== defaultArgsStr.value.trim())

const defaultEnvStr = computed(() =>
	(globalSettings.custom_env_vars ?? []).map((x) => x.join('=')).join(' '),
)
const envVars = ref(
	(instance.value.custom_env_vars ?? globalSettings.custom_env_vars ?? [])
		.map((x) => x.join('='))
		.join(' '),
)
const isEnvVarsModified = computed(() => envVars.value.trim() !== defaultEnvStr.value.trim())

const memory = ref({
	maximum: instance.value.memory?.maximum ?? globalSettings.memory.maximum,
})
const isMemoryModified = computed(
	() => Number(memory.value.maximum) !== Number(globalSettings.memory.maximum),
)
const { maxMemory, snapPoints } = (await useMemorySlider().catch(handleError)) as unknown as {
	maxMemory: number
	snapPoints: number[]
}

const editInstanceObject = computed(() => {
	return {
		java_path:
			isJavaPathModified.value && javaPath.value
				? javaPath.value.replace('java.exe', 'javaw.exe')
				: null,
		extra_launch_args: isJavaArgsModified.value
			? javaArgs.value.trim().split(/\s+/).filter(Boolean)
			: null,
		custom_env_vars: isEnvVarsModified.value
			? envVars.value
					.trim()
					.split(/\s+/)
					.filter(Boolean)
					.map((x) => x.split('=').filter(Boolean))
			: null,
		memory: isMemoryModified.value ? memory.value : null,
	}
})

watch(
	[javaPath, javaArgs, envVars, memory],
	async () => {
		await edit(instance.value.id, editInstanceObject.value)
	},
	{ deep: true },
)

const messages = defineMessages({
	javaInstallation: {
		id: 'instance.settings.tabs.java.java-installation',
		defaultMessage: 'Java installation',
	},
	javaPathPlaceholder: {
		id: 'instance.settings.tabs.java.java-path-placeholder',
		defaultMessage: 'Enter path to Java installation...',
	},
	javaMemory: {
		id: 'instance.settings.tabs.java.java-memory',
		defaultMessage: 'Memory allocated',
	},
	javaArguments: {
		id: 'instance.settings.tabs.java.java-arguments',
		defaultMessage: 'Java arguments',
	},
	enterJavaArguments: {
		id: 'instance.settings.tabs.java.enter-java-arguments',
		defaultMessage: 'Enter Java arguments...',
	},
	javaEnvironmentVariables: {
		id: 'instance.settings.tabs.java.java-environment-variables',
		defaultMessage: 'Environment variables',
	},
	enterEnvironmentVariables: {
		id: 'instance.settings.tabs.java.enter-environment-variables',
		defaultMessage: 'Enter environmental variables...',
	},
})
</script>

<template>
	<div>
		<JavaDetectionModal ref="javaDetectionModal" @submit="(val) => (javaPath = val.path)" />
		<div class="mb-2 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-extrabold text-contrast">
				{{ formatMessage(messages.javaInstallation) }}
			</h2>
			<ButtonStyled v-if="isJavaPathModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="javaPath = defaultJavaPath"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<div class="flex gap-4 p-4 bg-bg rounded-2xl">
			<div class="flex gap-3 items-start flex-1 min-w-0">
				<div
					class="w-10 h-10 flex items-center justify-center rounded-full bg-button-bg border-solid border-[1px] border-button-border p-2 mt-1 shrink-0 [&_svg]:h-full [&_svg]:w-full"
				>
					<CoffeeIcon />
				</div>
				<div class="flex flex-col gap-2 flex-1 min-w-0">
					<div class="mt-2 flex flex-wrap items-center gap-2">
						<span class="font-semibold leading-none">
							Рекомендуемая для этой версии: Java {{ optimalJava?.parsed_version }}
						</span>
						<span
							v-if="copiedPath"
							class="text-xs font-medium text-green"
						>
							Путь скопирован!
						</span>
					</div>
					<div class="flex gap-2 items-center">
						<StyledInput
							v-tooltip="copiedPath ? 'Скопировано!' : 'Копировать путь'"
							:model-value="activePath"
							autocomplete="off"
							:placeholder="formatMessage(messages.javaPathPlaceholder)"
							wrapper-class="flex-1 min-w-0 cursor-pointer"
							@click="copyJavaPath"
							@update:model-value="(val) => (javaPath = String(val))"
						/>
						<ButtonStyled
							:color="
								!hoveringTest && !testingJava
									? javaTestResult === true
										? 'green'
										: 'red'
									: 'standard'
							"
							color-fill="text"
						>
							<button
								v-tooltip="javaTestResult === true ? 'Java валидна' : 'Java не найдена или не подходит'"
								:disabled="testingJava"
								@click="testJavaInstallation(activePath, optimalJava?.parsed_version, true)"
								@mouseenter="hoveringTest = true"
								@mouseleave="hoveringTest = false"
							>
								<SpinnerIcon v-if="testingJava" class="animate-spin h-4 w-4" />
								<CheckCircleIcon
									v-else-if="javaTestResult === true && !hoveringTest"
									class="h-4 w-4"
								/>
								<XCircleIcon v-else-if="javaTestResult !== true && !hoveringTest" class="h-4 w-4" />
								<RefreshCwIcon v-else class="h-4 w-4" />
							</button>
						</ButtonStyled>
					</div>
					<div class="flex gap-2">
						<ButtonStyled>
							<button @click="handleDetectJava">
								<SearchIcon />
								Detect
							</button>
						</ButtonStyled>
						<ButtonStyled>
							<button @click="handleBrowseJava">
								<FolderSearchIcon />
								Browse
							</button>
						</ButtonStyled>
					</div>
				</div>
			</div>
		</div>

		<div class="mt-4 mb-2 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-extrabold text-contrast">
				{{ formatMessage(messages.javaMemory) }}
			</h2>
			<ButtonStyled v-if="isMemoryModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="memory = { maximum: globalSettings.memory.maximum }"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<Slider
			id="max-memory"
			v-model="memory.maximum"
			:min="512"
			:max="maxMemory"
			:step="64"
			:snap-points="snapPoints"
			:snap-range="512"
			unit="MB"
		/>

		<div class="mt-4 mb-2 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-extrabold text-contrast">
				{{ formatMessage(messages.javaArguments) }}
			</h2>
			<ButtonStyled v-if="isJavaArgsModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="javaArgs = defaultArgsStr"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<StyledInput
			id="java-args"
			v-model="javaArgs"
			autocomplete="off"
			:placeholder="formatMessage(messages.enterJavaArguments)"
			wrapper-class="w-full"
		/>

		<div class="mt-4 mb-2 flex items-center justify-between gap-2">
			<h2 class="m-0 text-lg font-extrabold text-contrast">
				{{ formatMessage(messages.javaEnvironmentVariables) }}
			</h2>
			<ButtonStyled v-if="isEnvVarsModified" type="transparent">
				<button
					v-tooltip="'Сбросить к значению по умолчанию'"
					@click="envVars = defaultEnvStr"
				>
					<RotateCounterClockwiseIcon />
				</button>
			</ButtonStyled>
		</div>
		<StyledInput
			id="env-vars"
			v-model="envVars"
			autocomplete="off"
			:placeholder="formatMessage(messages.enterEnvironmentVariables)"
			wrapper-class="w-full"
		/>
	</div>
</template>
