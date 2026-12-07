<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import { CheckIcon, PlusIcon, SpinnerIcon } from '@modrinth/assets'
import type { BrowseInstallContentType, CardAction, ProjectType, Tags } from '@modrinth/ui'
import {
	BrowsePageLayout,
	BrowseSidebar,
	commonMessages,
	defineMessages,
	injectNotificationManager,
	provideBrowseManager,
	requestInstall,
	useBrowseSearch,
	useDebugLogger,
	useVIntl,
} from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'

import { get_search_results_v3 } from '@/helpers/cache.js'
import { instance_listener } from '@/helpers/events.js'
import {
	get as getInstance,
	get_installed_project_ids as getInstalledProjectIds,
} from '@/helpers/instance'
import { get_categories, get_game_versions, get_loaders } from '@/helpers/tags'
import type { GameInstance } from '@/helpers/types'
import {
	type BreadcrumbDefinition,
	useBreadcrumb,
	useRootBreadcrumb,
} from '@/providers/breadcrumbs'
import { injectContentInstall } from '@/providers/content-install'

type HorizonModSearchItem = {
	project_id: string
	slug: string
	title: string
	description: string
	author: string
	downloads: number
	categories: string[]
	icon_url: string
	latest_version: string
	file_name: string
	file_size: number
}

type HorizonModSearchResponse = {
	hits: HorizonModSearchItem[]
	total_hits: number
	offset: number
	limit: number
}

type HorizonInstalledMod = {
	id: string
	name: string
	file_name: string
	enabled: boolean
	size: number
}

const { handleError, addNotification } = injectNotificationManager()
const { formatMessage } = useVIntl()
const debugLog = useDebugLogger('BrowseHorizon')
const route = useRoute()
const queryClient = useQueryClient()

const messages = defineMessages({
	gameVersionProvidedByInstance: {
		id: 'app.browse.game-version-provided-by-instance',
		defaultMessage: 'Provided by instance',
	},
	modLoaderProvidedByInstance: {
		id: 'app.browse.mod-loader-provided-by-instance',
		defaultMessage: 'Provided by instance',
	},
	providedByInstance: {
		id: 'app.browse.provided-by-instance',
		defaultMessage: 'Provided by instance',
	},
	syncFilterButton: {
		id: 'app.browse.sync-filter-button',
		defaultMessage: 'Sync',
	},
})

const instanceId = computed(() => (route.query.i as string | undefined) || undefined)
const instance = ref<GameInstance | null>(null)
const installedProjectIds = ref<string[]>([])
const installedHorizonIds = ref<Set<string>>(new Set())
const installingIds = ref<Set<string>>(new Set())
const instanceHideInstalled = ref(false)
const offline = ref(!navigator.onLine)

const { install: installContent } = injectContentInstall()

const projectType = computed<ProjectType>(() => {
	const raw = route.params.projectType as string | undefined
	if (raw === 'resourcepack' || raw === 'shader') return raw
	return 'mod'
})

const selectableProjectTypes = computed(() => {
	const suffix = instanceId.value ? `?i=${encodeURIComponent(instanceId.value)}` : ''
	return [
		{ label: 'Моды', href: `/browse/horizon/mod${suffix}` },
		{ label: 'Ресурспаки', href: `/browse/horizon/resourcepack${suffix}` },
		{ label: 'Шейдеры', href: `/browse/horizon/shader${suffix}` },
	]
})

const [categories, loaders, gameVersions] = await Promise.all([
	get_categories().catch(() => []),
	get_loaders().catch(() => []),
	get_game_versions().catch(() => []),
])

const HORIZON_MOD_CATEGORY_SLUGS = new Set([
	'adventure',
	'decoration',
	'economy',
	'equipment',
	'food',
	'game-mechanics',
	'library',
	'magic',
	'management',
	'minigame',
	'mobs',
	'optimization',
	'social',
	'storage',
	'technology',
	'transportation',
	'utility',
	'worldgen',
])

const tags = computed<Tags>(() => {
	const rawCats = categories ?? []
	if (projectType.value === 'mod') {
		return {
			categories: rawCats.filter(
				(c) => c.project_type === 'mod' && HORIZON_MOD_CATEGORY_SLUGS.has(c.name),
			),
			loaders: [],
			gameVersions: [],
		}
	}
	return {
		categories: rawCats,
		loaders: loaders ?? [],
		gameVersions: gameVersions ?? [],
	}
})

async function refreshInstanceAndInstalled() {
	if (!instanceId.value) return
	const inst = await getInstance(instanceId.value).catch(handleError)
	if (!inst) return
	instance.value = inst

	const [modrinthIds, horizonMods] = await Promise.all([
		getInstalledProjectIds(inst.id).catch(() => []),
		invoke<HorizonInstalledMod[]>('plugin:bedrock|horizon_list_installed_mods', {
			instancePath: inst.path,
		}).catch(() => []),
	])

	installedProjectIds.value = modrinthIds ?? []
	installedHorizonIds.value = new Set((horizonMods ?? []).map((m) => m.id))
}

await refreshInstanceAndInstalled()

const instanceBreadcrumb = instanceId.value
	? useBreadcrumb({
			slot: 'instance',
			id: () => `instance:${instanceId.value ?? ''}`,
			label: () => instance.value?.name ?? formatMessage(commonMessages.loadingLabel),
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
	id: () => `browse-horizon:${projectType.value}:${instanceId.value ?? 'global'}`,
	label: () => 'Поиск контента Horizon',
	to: () => route.fullPath,
}

if (instanceBreadcrumb) {
	useBreadcrumb(browseBreadcrumbDef, { parent: instanceBreadcrumb })
} else {
	useRootBreadcrumb(browseBreadcrumbDef)
}

const combinedProvidedFilters = computed(() => {
	if (!instance.value || projectType.value === 'mod') return []
	const gv = instance.value.game_version
	if (gv && tags.value.gameVersions.some((v) => v.version === gv)) {
		return [{ type: 'game_version', option: gv }]
	}
	return []
})

const installContext = computed(() => {
	if (!instance.value) return undefined
	return {
		id: instance.value.id,
		name: instance.value.name,
		loader: instance.value.loader,
		gameVersion: instance.value.game_version,
		iconSrc: instance.value.icon_path ? convertFileSrc(instance.value.icon_path) : null,
	}
})

async function installHorizonMod(result: Labrinth.Search.v3.ResultSearchProject) {
	if (!instance.value) return
	const id = result.project_id
	if (installingIds.value.has(id) || installedHorizonIds.value.has(id)) return

	const next = new Set(installingIds.value)
	next.add(id)
	installingIds.value = next

	try {
		const latestVersion = (result as any).latest_version as string | undefined
		const installed = await invoke<HorizonInstalledMod>('plugin:bedrock|horizon_install_mod', {
			instancePath: instance.value.path,
			projectId: id,
			version: latestVersion ?? null,
		})
		const updated = new Set(installedHorizonIds.value)
		updated.add(installed.id)
		installedHorizonIds.value = updated
		addNotification({
			title: 'Мод установлен',
			text: `${installed.name} добавлен в сборку ${instance.value.name}`,
			type: 'success',
		})
	} catch (err) {
		handleError(err as Error)
	} finally {
		const done = new Set(installingIds.value)
		done.delete(id)
		installingIds.value = done
	}
}

function getCardActions(
	result: Labrinth.Search.v3.ResultSearchProject,
	currentType: string,
): CardAction[] {
	if (currentType === 'mod') {
		const id = result.project_id
		const isInstalled = installedHorizonIds.value.has(id)
		const isInstalling = installingIds.value.has(id)
		return [
			{
				key: 'install-horizon-mod',
				label: formatMessage(
					isInstalled
						? commonMessages.installedLabel
						: isInstalling
							? commonMessages.installingLabel
							: commonMessages.installButton,
				),
				icon: isInstalling ? SpinnerIcon : isInstalled ? CheckIcon : PlusIcon,
				iconClass: isInstalling ? 'animate-spin' : undefined,
				disabled: isInstalled || isInstalling || !instance.value,
				color: 'brand',
				type: 'outlined',
				onClick: () => installHorizonMod(result),
			},
		]
	}

	const isInstalled = installedProjectIds.value.includes(result.project_id)
	const isInstalling = installingIds.value.has(result.project_id)
	return [
		{
			key: 'install-modrinth',
			label: formatMessage(
				isInstalled
					? commonMessages.installedLabel
					: isInstalling
						? commonMessages.installingLabel
						: commonMessages.installButton,
			),
			icon: isInstalling ? SpinnerIcon : isInstalled ? CheckIcon : PlusIcon,
			iconClass: isInstalling ? 'animate-spin' : undefined,
			disabled: isInstalled || isInstalling || !instance.value,
			color: 'brand',
			type: 'outlined',
			onClick: async () => {
				if (!instance.value) return
				const next = new Set(installingIds.value)
				next.add(result.project_id)
				installingIds.value = next
				try {
					await requestInstall({
						project: result,
						contentType: currentType as BrowseInstallContentType,
						mode: 'immediate',
						selectedFilters: searchState.currentFilters.value,
						providedFilters: combinedProvidedFilters.value,
						overriddenProvidedFilterTypes: searchState.overriddenProvidedFilterTypes.value,
						targetPreferences: {
							instanceId: instance.value.id,
							gameVersion: instance.value.game_version,
							loader: instance.value.loader,
						},
						installContent: async (req) => {
							await installContent(req)
						},
					})
					installedProjectIds.value = [...installedProjectIds.value, result.project_id]
				} catch (err) {
					handleError(err as Error)
				} finally {
					const done = new Set(installingIds.value)
					done.delete(result.project_id)
					installingIds.value = done
				}
			},
		},
	]
}

async function search(requestParams: string) {
	if (projectType.value === 'mod') {
		debugLog('searching horizon mods', requestParams)
		const params = new URLSearchParams(requestParams)
		const query = params.get('query') || undefined
		const limit = parseInt(params.get('limit') || '20', 10) || 20
		const offset = parseInt(params.get('offset') || '0', 10) || 0
		const sort = params.get('index') || 'downloads'
		const selectedCategories = new Set<string>()
		for (const f of searchState?.currentFilters?.value ?? []) {
			if (f.type === 'category' && !f.negative && f.option) {
				selectedCategories.add(f.option)
			}
		}
		const facetsRaw = params.get('facets')
		if (facetsRaw) {
			try {
				const groups = JSON.parse(facetsRaw) as string[][]
				for (const g of groups) {
					for (const item of g) {
						if (typeof item === 'string' && item.startsWith('categories:')) {
							selectedCategories.add(item.slice('categories:'.length))
						}
					}
				}
			} catch {
				// ignore malformed facets
			}
		}

		const res = await invoke<HorizonModSearchResponse>('plugin:bedrock|horizon_search_mods', {
			query,
			offset,
			limit,
			sort,
			categories: selectedCategories.size > 0 ? Array.from(selectedCategories) : null,
		})

		const hits = res.hits.map((item) => ({
			project_id: item.project_id,
			slug: item.slug,
			name: item.title,
			title: item.title,
			summary: item.description,
			downloads: item.downloads,
			icon_url: item.icon_url,
			categories: item.categories,
			display_categories: item.categories,
			loaders: ['horizon'],
			project_types: ['mod'],
			author: item.author || (item as any).authors?.[0] || 'Horizon',
			latest_version: item.latest_version,
			installed: installedHorizonIds.value.has(item.project_id),
		})) as unknown as Labrinth.Search.v3.ResultSearchProject[]

		return {
			projectHits: hits,
			serverHits: [],
			total_hits: res.total_hits,
			per_page: res.limit,
		}
	}

	debugLog('searching modrinth v3 for horizon instance', requestParams)
	const rawResults = await queryClient.fetchQuery({
		queryKey: ['search', 'horizon-v3', requestParams],
		queryFn: () =>
			get_search_results_v3(requestParams, 'must_revalidate') as Promise<{
				result: Labrinth.Search.v3.SearchResults & {
					hits: (Labrinth.Search.v3.ResultSearchProject & { installed?: boolean })[]
				}
			} | null>,
		staleTime: 30_000,
	})

	if (!rawResults?.result) {
		return {
			projectHits: [],
			serverHits: [],
			total_hits: 0,
			per_page: 20,
		}
	}

	const hits = rawResults.result.hits ?? []
	for (const hit of hits) {
		if (installedProjectIds.value.includes(hit.project_id)) {
			hit.installed = true
		}
	}

	return {
		projectHits: hits,
		serverHits: [],
		total_hits: rawResults.result.total_hits ?? hits.length,
		per_page: rawResults.result.limit ?? 20,
	}
}

const searchState = useBrowseSearch({
	projectType,
	tags,
	providedFilters: combinedProvidedFilters,
	search,
	persistentQueryParams: ['i'],
})

await searchState.refreshSearch()

const lockedFilterMessages = computed(() => ({
	gameVersion: formatMessage(messages.gameVersionProvidedByInstance),
	modLoader: formatMessage(messages.modLoaderProvidedByInstance),
	environment: formatMessage(messages.gameVersionProvidedByInstance),
	syncButton: formatMessage(messages.syncFilterButton),
	providedBy: formatMessage(messages.providedByInstance),
}))

let unlistenProfiles: (() => void) | null = null
let isUnmounted = false

onMounted(() => {
	instance_listener(async (event: { event: string; instance_id: string }) => {
		if (instance.value && event.instance_id === instance.value.id && event.event === 'synced') {
			await refreshInstanceAndInstalled()
			await searchState.refreshSearch()
		}
	})
		.then((unlisten) => {
			if (isUnmounted) {
				unlisten()
				return
			}
			unlistenProfiles = unlisten
		})
		.catch(handleError)
})

onUnmounted(() => {
	isUnmounted = true
	unlistenProfiles?.()
})

watch([instanceId, projectType], () => {
	void refreshInstanceAndInstalled()
})

provideBrowseManager({
	tags,
	projectType,
	...searchState,
	getProjectLink: (result: Labrinth.Search.v3.ResultSearchProject) => {
		if (projectType.value === 'mod') {
			return {
				path: `/horizon-mod/${result.project_id ?? result.slug}`,
				query: { ...route.query, b: route.fullPath },
			}
		}
		return {
			path: `/project/${result.project_id ?? result.slug}`,
			query: { ...route.query, b: route.fullPath },
		}
	},
	selectableProjectTypes,
	showProjectTypeTabs: computed(() => true),
	variant: 'app',
	getCardActions,
	installContext,
	providedFilters: combinedProvidedFilters,
	hideInstalled: instanceHideInstalled,
	showHideInstalled: computed(() => !!instance.value),
	hideInstalledLabel: computed(() => formatMessage(commonMessages.hideInstalledContentLabel)),
	offline,
	lockedFilterMessages,
})
</script>

<template>
	<div class="flex flex-col gap-3 p-6">
		<BrowsePageLayout />
		<Teleport to="#sidebar-teleport-target">
			<BrowseSidebar />
		</Teleport>
	</div>
</template>
