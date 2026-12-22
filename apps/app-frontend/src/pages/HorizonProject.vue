<template>
	<div v-if="projectData">
		<Teleport to="#sidebar-teleport-target">
			<ProjectSidebarCompatibility
				:project="projectData"
				:tags="{ loaders: allLoaders, gameVersions: allGameVersions }"
				:project-v3="projectV3"
				class="project-sidebar-section"
			/>
			<ProjectSidebarLinks
				link-target="_blank"
				:project="projectData"
				:project-v3="projectV3"
				class="project-sidebar-section"
			/>
			<ProjectSidebarTags :project="projectData" class="project-sidebar-section" />
			<ProjectSidebarCreators
				:members="members"
				:org-link="(slug) => `https://github.com/${slug}`"
				:user-link="
					(username) =>
						username === 'Horizon'
							? 'https://gitlab.com/horizon-rust'
							: `https://github.com/${encodeURIComponent(username)}`
				"
				link-target="_blank"
				user-link-target="_blank"
				class="project-sidebar-section"
			/>
			<ProjectSidebarDetails
				:project="projectData"
				:has-versions="versions.length > 0"
				link-target="_blank"
				class="project-sidebar-section"
			/>
		</Teleport>

		<div class="flex flex-col gap-4 p-6">
			<div
				v-if="projectInstallTarget"
				class="sticky top-0 z-20 -mx-6 -mt-6 flex items-center justify-between gap-3 rounded-tl-[--radius-xl] border-0 border-b border-solid border-surface-5 bg-surface-1 px-3 py-4"
			>
				<BrowseInstallHeader :target="projectInstallTarget" />
				<ButtonStyled circular size="standard" :color="isTranslated ? 'brand' : 'surface'">
					<button
						v-tooltip="isTranslated ? 'Показать оригинал' : 'Перевести на русский'"
						:aria-label="isTranslated ? 'Показать оригинал' : 'Перевести на русский'"
						:disabled="isTranslating"
						@click="toggleTranslation"
					>
						<SpinnerIcon v-if="isTranslating" class="animate-spin text-lg" />
						<svg
							v-else
							xmlns="http://www.w3.org/2000/svg"
							width="20"
							height="20"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="2"
							stroke-linecap="round"
							stroke-linejoin="round"
							class="icon icon-tabler icons-tabler-outline icon-tabler-language-hiragana"
						>
							<path stroke="none" d="M0 0h24v24H0z" fill="none" />
							<path d="M4 5h7" />
							<path d="M7 4c0 4.846 0 7 .5 8" />
							<path
								d="M10 8.5c0 2.286 -2 4.5 -3.5 4.5s-2.5 -1.135 -2.5 -2c0 -2 1 -3 3 -3s5 .57 5 2.857c0 1.524 -.667 2.571 -2 3.143"
							/>
							<path d="M12 20l4 -9l4 9" />
							<path d="M19.1 18h-6.2" />
						</svg>
					</button>
				</ButtonStyled>
			</div>

			<InstanceIndicator v-if="instance && !projectInstallTarget" :instance="instance" />

			<ProjectPageHeader
				:project="projectData"
				:project-v3="projectV3"
				:show-status-badge="false"
				@category="handleCategoryClick"
			>
				<template #actions>
					<ButtonStyled
						:color="isInstalled ? 'standard' : 'brand'"
						:type="isInstalled ? 'outlined' : 'standard'"
						size="large"
					>
						<button
							type="button"
							:disabled="isInstalled || isInstalling || !instance"
							@click="installMod()"
						>
							<SpinnerIcon v-if="isInstalling" class="animate-spin" />
							<CheckIcon v-else-if="isInstalled" />
							<DownloadIcon v-else />
							{{
								isInstalled
									? formatMessage(commonMessages.installedLabel)
									: isInstalling
										? formatMessage(commonMessages.installingLabel)
										: formatMessage(commonMessages.installButton)
							}}
						</button>
					</ButtonStyled>

					<ButtonStyled circular size="large" :color="isTranslated ? 'brand' : 'standard'">
						<button
							v-tooltip="isTranslated ? 'Показать оригинал' : 'Перевести на русский'"
							:aria-label="isTranslated ? 'Показать оригинал' : 'Перевести на русский'"
							:disabled="isTranslating"
							@click="toggleTranslation"
						>
							<SpinnerIcon v-if="isTranslating" class="animate-spin size-5" />
							<svg
								v-else
								xmlns="http://www.w3.org/2000/svg"
								width="22"
								height="22"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="2"
								stroke-linecap="round"
								stroke-linejoin="round"
								class="icon icon-tabler icons-tabler-outline icon-tabler-language-hiragana"
							>
								<path stroke="none" d="M0 0h24v24H0z" fill="none" />
								<path d="M4 5h7" />
								<path d="M7 4c0 4.846 0 7 .5 8" />
								<path
									d="M10 8.5c0 2.286 -2 4.5 -3.5 4.5s-2.5 -1.135 -2.5 -2c0 -2 1 -3 3 -3s5 .57 5 2.857c0 1.524 -.667 2.571 -2 3.143"
								/>
								<path d="M12 20l4 -9l4 9" />
								<path d="M19.1 18h-6.2" />
							</svg>
						</button>
					</ButtonStyled>

					<ButtonStyled circular size="large" type="transparent">
						<TeleportOverflowMenu
							:options="projectHeaderMoreActions"
							tooltip="More options"
							aria-label="More options"
						>
							<MoreVerticalIcon />
						</TeleportOverflowMenu>
					</ButtonStyled>
				</template>
			</ProjectPageHeader>

			<div class="nav-tabs flex items-center gap-2 border-0 border-b border-solid border-divider pb-2">
				<button
					type="button"
					class="tab-btn px-3 py-1.5 rounded-lg text-sm font-semibold border-0 cursor-pointer transition-colors"
					:class="
						activeTab === 'description'
							? 'bg-button-bg text-contrast'
							: 'bg-transparent text-secondary hover:text-primary'
					"
					@click="activeTab = 'description'"
				>
					Описание
				</button>
				<button
					type="button"
					class="tab-btn px-3 py-1.5 rounded-lg text-sm font-semibold border-0 cursor-pointer transition-colors"
					:class="
						activeTab === 'versions'
							? 'bg-button-bg text-contrast'
							: 'bg-transparent text-secondary hover:text-primary'
					"
					@click="activeTab = 'versions'"
				>
					Версии ({{ versions.length }})
				</button>
			</div>

			<Card v-if="activeTab === 'description'">
				<ProjectPageDescription :description="displayedDescription" />
			</Card>

			<div v-else>
				<ProjectPageVersions
					:loaders="allLoaders"
					:game-versions="allGameVersions"
					:versions="versions"
					:project="projectData"
				>
					<template #actions="{ version }">
						<IconButton
							v-tooltip="
								isInstalled
									? formatMessage(commonMessages.installedLabel)
									: formatMessage(commonMessages.installButton)
							"
							type="quiet"
							:color="isInstalled ? undefined : 'green'"
							:label="
								isInstalled
									? formatMessage(commonMessages.installedLabel)
									: formatMessage(commonMessages.installButton)
							"
							:disabled="isInstalling || isInstalled || !instance"
							@click.stop="installMod(version.version_number)"
						>
							<CheckIcon v-if="isInstalled" />
							<DownloadIcon v-else />
						</IconButton>
						<ButtonLink
							v-tooltip="formatMessage(commonMessages.openInBrowserButton)"
							type="quiet"
							:href="details?.website_url || `https://playhorizon.dev/mods/${modId}`"
							target="_blank"
							:aria-label="formatMessage(commonMessages.openInBrowserButton)"
							class="!w-9 !px-0 !rounded-full"
						>
							<ExternalIcon />
						</ButtonLink>
					</template>
				</ProjectPageVersions>
			</div>
		</div>
	</div>
	<div v-else class="p-6 text-secondary">Мод не найден в каталоге Horizon.</div>
</template>

<script setup lang="ts">
import {
	CheckIcon,
	CodeIcon,
	DownloadIcon,
	ExternalIcon,
	GlobeIcon,
	MoreVerticalIcon,
	ReportIcon,
	SpinnerIcon,
} from '@modrinth/assets'
import {
	BrowseInstallHeader,
	ButtonLink,
	ButtonStyled,
	Card,
	commonMessages,
	IconButton,
	injectNotificationManager,
	ProjectPageDescription,
	ProjectPageHeader,
	ProjectPageVersions,
	ProjectSidebarCompatibility,
	ProjectSidebarCreators,
	ProjectSidebarDetails,
	ProjectSidebarLinks,
	ProjectSidebarTags,
	TeleportOverflowMenu,
	useVIntl,
} from '@modrinth/ui'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import InstanceIndicator from '@/components/ui/InstanceIndicator.vue'
import { get as getInstance } from '@/helpers/instance'
import { get_game_versions, get_loaders } from '@/helpers/tags'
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
	sha256: string
	download_url: string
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
	tags: string[]
	icon_url: string
	source: string | null
	issues_url: string | null
	website_url: string
	license: string | null
	published: string | null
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
const { formatMessage } = useVIntl()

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

const [allLoaders, allGameVersions] = await Promise.all([
	get_loaders().catch(() => []),
	get_game_versions().catch(() => []),
])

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
	id: () => `browse-horizon:mod:${instanceId.value ?? 'global'}`,
	label: () => 'Поиск контента Horizon',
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

const projectInstallContext = computed(() => {
	if (!instance.value) return undefined
	return {
		id: instance.value.id,
		name: instance.value.name,
		loader: instance.value.loader,
		gameVersion: instance.value.game_version,
		iconSrc: instance.value.icon_path ? convertFileSrc(instance.value.icon_path) : null,
	}
})

const projectInstallTarget = computed(() => {
	const ctx = projectInstallContext.value
	if (!ctx) return null
	return {
		name: ctx.name,
		iconSrc: ctx.iconSrc,
		serverId: null,
		gameVersion: ctx.gameVersion ?? null,
		loader: ctx.loader ?? null,
		back: {
			to: `/browse/horizon/mod?i=${encodeURIComponent(ctx.id)}`,
			label: formatMessage(commonMessages.backButton),
		},
	}
})

const displayedSummary = computed(() =>
	isTranslated.value && translatedSummary.value
		? translatedSummary.value
		: (details.value?.summary ?? ''),
)

const displayedDescription = computed(() =>
	isTranslated.value && translatedDescription.value
		? translatedDescription.value
		: (details.value?.description ?? ''),
)

const projectData = computed<any>(() => {
	const d = details.value
	if (!d) return null
	const publishedIso = d.published ? new Date(d.published).toISOString() : new Date().toISOString()
	const gameVersions = Array.from(new Set(d.versions.map((v) => v.game).filter(Boolean)))
	return {
		id: d.project_id,
		slug: d.slug,
		project_type: 'mod',
		actualProjectType: 'mod',
		title: d.title,
		name: d.title,
		description: displayedSummary.value || d.summary,
		body: displayedDescription.value || d.description,
		status: 'approved',
		downloads: d.downloads,
		followers: 0,
		categories: d.categories,
		additional_categories: d.tags ?? [],
		icon_url: d.icon_url,
		client_side: 'required',
		server_side: 'optional',
		loaders: ['horizon'],
		game_versions: gameVersions.length > 0 ? gameVersions : ['26.3'],
		source_url: d.source || null,
		issues_url: d.issues_url || null,
		wiki_url: null,
		discord_url: null,
		donation_urls: [],
		license: {
			id: d.license || 'Custom',
			name: d.license || 'Horizon Registry',
			url: d.website_url,
		},
		published: publishedIso,
		updated: publishedIso,
		versions: d.versions.map((v) => v.version),
		gallery: [],
	}
})

const projectV3 = computed<any>(() => {
	const d = details.value
	if (!d) return null
	return {
		status: 'approved',
		project_types: ['mod'],
		mrpack_loaders: [],
		environment: ['client_and_server'],
		minecraft_server: null,
		minecraft_java_server: null,
		link_urls: {
			site: {
				url: d.website_url,
				platform: 'site',
				donation: false,
			},
		},
	}
})

const members = computed(() => {
	const d = details.value
	if (!d) return []
	const authors = d.authors.length > 0 ? d.authors : ['Horizon']
	return authors.map((author, idx) => ({
		id: `horizon-author-${author}-${idx}`,
		role: idx === 0 ? 'Creator' : 'Author',
		is_owner: idx === 0,
		accepted: true,
		user: {
			id: `horizon-user-${author}`,
			username: author,
			avatar_url:
				author === 'Horizon'
					? 'https://avatars.githubusercontent.com/horizon-rust?s=64'
					: `https://avatars.githubusercontent.com/${encodeURIComponent(author)}?s=64`,
		},
	}))
})

const versions = computed<any[]>(() => {
	const d = details.value
	if (!d) return []
	const publishedIso = d.published ? new Date(d.published).toISOString() : new Date().toISOString()
	return d.versions.map((v) => ({
		id: v.version,
		project_id: d.project_id,
		name: `${d.title} ${v.version}`,
		version_number: v.version,
		version_type: 'release',
		downloads: d.downloads,
		game_versions: [v.game || '26.3'],
		loaders: ['horizon'],
		featured: false,
		date_published: publishedIso,
		files: [
			{
				url: v.download_url,
				filename: v.file_name,
				primary: true,
				size: v.file_size,
				hashes: v.sha256 ? { sha256: v.sha256 } : {},
			},
		],
		dependencies: [],
	}))
})

const projectHeaderMoreActions = computed(() => {
	const actions: any[] = [
		{
			id: 'open-playhorizon',
			label: 'Открыть на playhorizon.dev',
			icon: GlobeIcon,
			action: () => {
				if (details.value?.website_url) void openUrl(details.value.website_url)
			},
		},
	]
	if (details.value?.source) {
		actions.push({
			id: 'open-source',
			label: 'Исходный код',
			icon: CodeIcon,
			action: () => {
				if (details.value?.source) void openUrl(details.value.source)
			},
		})
	}
	if (details.value?.issues_url) {
		actions.push({
			id: 'report-issue',
			label: 'Сообщить о проблеме',
			icon: ReportIcon,
			color: 'red',
			action: () => {
				if (details.value?.issues_url) void openUrl(details.value.issues_url)
			},
		})
	}
	return actions
})

function handleCategoryClick(category: string) {
	const base = `/browse/horizon/mod?f=categories:${encodeURIComponent(category)}`
	void router.push(
		instanceId.value ? `${base}&i=${encodeURIComponent(instanceId.value)}` : base,
	)
}

async function translateText(text: string): Promise<string> {
	if (!text.trim()) return text
	const url = `https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl=ru&dt=t&q=${encodeURIComponent(text)}`
	const res = await fetch(url)
	if (!res.ok) throw new Error(`HTTP ${res.status}`)
	const data = await res.json()
	if (!Array.isArray(data) || !Array.isArray(data[0])) return text
	return data[0].map((item: any) => item?.[0] ?? '').join('')
}

async function toggleTranslation() {
	if (!details.value || isTranslating.value) return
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
		const [trSum, trDesc] = await Promise.all([
			translateText(details.value.summary),
			translateText(details.value.description),
		])
		translatedSummary.value = trSum
		translatedDescription.value = trDesc
		isTranslated.value = true
	} catch (err) {
		handleError(err as Error)
	} finally {
		isTranslating.value = false
	}
}

async function installMod(version?: string) {
	if (!instance.value || !details.value || isInstalling.value || isInstalled.value) return
	isInstalling.value = true
	try {
		const installed = await invoke<HorizonInstalledMod>('plugin:bedrock|horizon_install_mod', {
			instancePath: instance.value.path,
			projectId: details.value.project_id,
			version: version ?? null,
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
</script>

<style scoped>
.project-sidebar-section {
	@apply rounded-xl bg-bg-raised p-4;
}
</style>
