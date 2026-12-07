<script setup lang="ts">
import {
	ArrowLeftIcon,
	CheckIcon,
	DownloadIcon,
	ExternalIcon,
	PlusIcon,
	SpinnerIcon,
} from '@modrinth/assets'
import { Button, injectNotificationManager } from '@modrinth/ui'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { get as getInstance } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'
import {
	type BreadcrumbDefinition,
	useBreadcrumb,
	useRootBreadcrumb,
} from '@/providers/breadcrumbs'

type HorizonModVersionInfo = {
	version: string
	game: string
	file_name: string
	file_size: number
}

type HorizonModDetails = {
	project_id: string
	slug: string
	title: string
	summary: string
	description: string
	authors: string[]
	downloads: number
	categories: string[]
	icon_url: string
	source: string | null
	versions: HorizonModVersionInfo[]
}

type HorizonInstalledMod = {
	id: string
	name: string
	file_name: string
	enabled: boolean
	size: number
}

const route = useRoute()
const router = useRouter()
const { handleError, addNotification } = injectNotificationManager()

const modId = computed(() => String(route.params.id ?? ''))
const instanceId = computed(() => (route.query.i as string | undefined) || undefined)
const backUrl = computed(() => {
	const b = route.query.b
	if (typeof b === 'string' && b.startsWith('/browse/')) return b
	if (instanceId.value) return `/browse/horizon/mod?i=${encodeURIComponent(instanceId.value)}`
	return '/browse/horizon/mod'
})

const details = ref<HorizonModDetails | null>(null)
const instance = ref<GameInstance | null>(null)
const isInstalled = ref(false)
const isInstalling = ref(false)
const activeTab = ref<'description' | 'versions'>('description')

const isTranslated = ref(false)
const isTranslating = ref(false)
const translatedSummary = ref<string | null>(null)
const translatedDescription = ref<string | null>(null)

async function loadData() {
	if (!modId.value) return
	isTranslated.value = false
	translatedSummary.value = null
	translatedDescription.value = null

	const [modData, inst] = await Promise.all([
		invoke<HorizonModDetails>('plugin:bedrock|horizon_get_mod_details', {
			projectId: modId.value,
		}).catch((err) => {
			handleError(err as Error)
			return null
		}),
		instanceId.value ? getInstance(instanceId.value).catch(() => null) : Promise.resolve(null),
	])

	details.value = modData
	instance.value = inst

	if (inst) {
		const installed = await invoke<HorizonInstalledMod[]>(
			'plugin:bedrock|horizon_list_installed_mods',
			{ instancePath: inst.path },
		).catch(() => [])
		isInstalled.value = (installed ?? []).some((m) => m.id === modId.value)
	} else {
		isInstalled.value = false
	}
}

await loadData()

watch([modId, instanceId], () => {
	void loadData()
})

const instanceBreadcrumb = instanceId.value
	? useBreadcrumb({
			slot: 'instance',
			id: () => `instance:${instanceId.value ?? ''}`,
			label: () => instance.value?.name ?? 'Сборка',
			visual: () => ({
				type: 'image',
				src: instance.value?.icon_path ? convertFileSrc(instance.value.icon_path) : undefined,
				alt: instance.value?.name,
				tintBy: instanceId.value ?? '',
			}),
			to: () => `/instance/${encodeURIComponent(instanceId.value ?? '')}/`,
		})
	: undefined

const browseBreadcrumbDef: BreadcrumbDefinition = {
	slot: 'browse',
	id: () => `browse-horizon:${instanceId.value ?? 'global'}`,
	label: () => 'Поиск модов Horizon',
	to: () => backUrl.value,
}

const browseBreadcrumb = instanceBreadcrumb
	? useBreadcrumb(browseBreadcrumbDef, { parent: instanceBreadcrumb })
	: useRootBreadcrumb(browseBreadcrumbDef)

useBreadcrumb(
	{
		slot: 'project',
		id: () => `horizon-mod:${modId.value}`,
		label: () => details.value?.title ?? modId.value,
		visual: () => ({
			type: 'image',
			src: details.value?.icon_url,
			alt: details.value?.title ?? modId.value,
			tintBy: modId.value,
		}),
		to: () => route.fullPath,
	},
	{ parent: browseBreadcrumb },
)

async function translateText(text: string): Promise<string> {
	if (!text.trim()) return text
	const url = `https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl=ru&dt=t&q=${encodeURIComponent(text)}`
	const res = await fetch(url)
	if (!res.ok) throw new Error(`HTTP ${res.status}`)
	const json = await res.json()
	if (Array.isArray(json) && Array.isArray(json[0])) {
		return json[0].map((item: any) => item[0] || '').join('')
	}
	return text
}

async function toggleTranslation() {
	if (!details.value) return
	if (isTranslated.value) {
		isTranslated.value = false
		return
	}
	if (translatedDescription.value !== null) {
		isTranslated.value = true
		return
	}
	isTranslating.value = true
	try {
		const [sumTr, descTr] = await Promise.all([
			translateText(details.value.summary),
			translateText(details.value.description),
		])
		translatedSummary.value = sumTr
		translatedDescription.value = descTr
		isTranslated.value = true
	} catch (err) {
		handleError(err as Error)
	} finally {
		isTranslating.value = false
	}
}

async function installVersion(version?: string) {
	if (!instance.value || !details.value || isInstalling.value) return
	isInstalling.value = true
	try {
		const installed = await invoke<HorizonInstalledMod>('plugin:bedrock|horizon_install_mod', {
			instancePath: instance.value.path,
			projectId: details.value.project_id,
			version: version ?? details.value.versions[0]?.version ?? null,
		})
		isInstalled.value = true
		addNotification({
			title: 'Мод установлен',
			text: `${installed.name} добавлен в сборку ${instance.value.name}`,
			type: 'success',
		})
	} catch (err) {
		handleError(err as Error)
	} finally {
		isInstalling.value = false
	}
}

function formatSize(bytes: number): string {
	if (bytes < 1024) return `${bytes} B`
	if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
	return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}
</script>

<template>
	<div class="p-6 max-w-5xl mx-auto flex flex-col gap-5">
		<div class="flex items-center justify-between gap-3">
			<Button type="base" @click="router.push(backUrl)">
				<ArrowLeftIcon />
				Назад к поиску
			</Button>
			<div class="flex items-center gap-2">
				<Button
					type="base"
					:disabled="isTranslating || !details"
					@click="toggleTranslation"
				>
					<SpinnerIcon v-if="isTranslating" class="animate-spin" />
					<span>{{ isTranslated ? 'Показать оригинал' : 'Перевести' }}</span>
				</Button>
				<Button
					v-if="details"
					type="base"
					@click="openUrl(`https://playhorizon.dev/mods/${details.slug}`)"
				>
					<ExternalIcon />
					Открыть на playhorizon.dev
				</Button>
			</div>
		</div>

		<div
			v-if="details"
			class="rounded-2xl bg-bg-raised border border-solid border-surface-5 p-6 flex flex-col sm:flex-row gap-5 items-start sm:items-center justify-between"
		>
			<div class="flex items-center gap-4 min-w-0">
				<img
					:src="details.icon_url"
					:alt="details.title"
					class="size-20 rounded-2xl object-cover bg-surface-3 shrink-0"
					@error="($event.target as HTMLImageElement).style.display = 'none'"
				/>
				<div class="flex flex-col gap-1.5 min-w-0">
					<div class="flex items-center gap-2 flex-wrap">
						<h1 class="m-0 text-2xl font-bold text-contrast">{{ details.title }}</h1>
						<span class="px-2 py-0.5 rounded-full text-xs font-semibold bg-surface-4 text-brand">
							Horizon 26.3
						</span>
					</div>
					<p class="m-0 text-sm text-secondary">
						{{ isTranslated && translatedSummary ? translatedSummary : details.summary }}
					</p>
					<div class="flex items-center gap-4 text-xs text-secondary mt-1">
						<span>Автор: {{ details.authors.join(', ') || 'Horizon Community' }}</span>
						<span class="flex items-center gap-1">
							<DownloadIcon class="size-3.5" />
							{{ details.downloads.toLocaleString('ru-RU') }}
						</span>
					</div>
				</div>
			</div>

			<Button
				type="outlined"
				color="brand"
				:disabled="isInstalled || isInstalling || !instance"
				class="shrink-0"
				@click="installVersion()"
			>
				<SpinnerIcon v-if="isInstalling" class="animate-spin" />
				<CheckIcon v-else-if="isInstalled" />
				<PlusIcon v-else />
				{{ isInstalled ? 'Установлено' : isInstalling ? 'Установка...' : 'Установить' }}
			</Button>
		</div>

		<div v-if="details" class="flex items-center gap-2">
			<Button
				:type="activeTab === 'description' ? 'colored' : 'base'"
				:color="activeTab === 'description' ? 'brand' : undefined"
				@click="activeTab = 'description'"
			>
				Описание
			</Button>
			<Button
				:type="activeTab === 'versions' ? 'colored' : 'base'"
				:color="activeTab === 'versions' ? 'brand' : undefined"
				@click="activeTab = 'versions'"
			>
				Версии ({{ details.versions.length }})
			</Button>
		</div>

		<div
			v-if="details && activeTab === 'description'"
			class="rounded-2xl bg-bg-raised border border-solid border-surface-5 p-6 text-primary whitespace-pre-wrap leading-relaxed"
		>
			{{ isTranslated && translatedDescription ? translatedDescription : details.description }}
		</div>

		<div
			v-else-if="details && activeTab === 'versions'"
			class="rounded-2xl bg-bg-raised border border-solid border-surface-5 divide-y divide-surface-4 overflow-hidden"
		>
			<div
				v-for="ver in details.versions"
				:key="ver.version"
				class="p-4 flex items-center justify-between gap-4"
			>
				<div class="flex flex-col gap-0.5">
					<span class="font-semibold text-contrast">{{ ver.version }}</span>
					<span class="text-xs text-secondary">
						Minecraft {{ ver.game }} • {{ ver.file_name }} • {{ formatSize(ver.file_size) }}
					</span>
				</div>
				<Button
					type="outlined"
					color="brand"
					size="sm"
					:disabled="isInstalling || !instance"
					@click="installVersion(ver.version)"
				>
					<DownloadIcon />
					Установить
				</Button>
			</div>
		</div>
	</div>
</template>
