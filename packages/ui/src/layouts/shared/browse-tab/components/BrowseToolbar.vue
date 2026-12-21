<script setup lang="ts">
import {
	ArrowUpDownIcon,
	FilterIcon,
	GridIcon,
	ImageIcon,
	ListIcon,
	ListOrderedIcon,
	RotateCounterClockwiseIcon,
	SearchIcon,
	SpinnerIcon,
} from '@modrinth/assets'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import Admonition from '#ui/components/base/Admonition.vue'
import ButtonStyled from '#ui/components/base/ButtonStyled.vue'
import { Button, IconButton } from '#ui/components/base/buttons'
import Combobox, { type ComboboxOption } from '#ui/components/base/Combobox.vue'
import Input from '#ui/components/base/inputs/Input.vue'
import ListToolbar from '#ui/components/base/ListToolbar.vue'
import Pagination from '#ui/components/base/Pagination.vue'
import SelectMenu, { type SelectMenuOption } from '#ui/components/base/SelectMenu.vue'
import ToolbarTabs, { type ToolbarTab } from '#ui/components/base/tabs/ToolbarTabs.vue'
import { defineMessages, useVIntl } from '#ui/composables/i18n'
import { commonMessages, formatProjectTypeSentence } from '#ui/utils/common-messages'
import { MAX_SEARCH_QUERY_LENGTH, type SortType } from '#ui/utils/search'

import { useSearchTranslation } from '../composables/use-search-translation'
import { browseMessages } from '../messages'
import { injectBrowseManager } from '../providers/browse-manager'

defineProps<{
	stacked?: boolean
}>()

const ctx = injectBrowseManager()
const { view } = ctx
const route = useRoute()
const router = useRouter()
const { formatMessage } = useVIntl()

const isPickingRandom = ref(false)

async function handleRandomProject() {
	if (isPickingRandom.value) return
	try {
		isPickingRandom.value = true
		const item = await view.fetchRandomItem()
		if (!item) return
		const link = view.isServerType.value ? ctx.links.server(item) : ctx.links.project(item)
		if (link) {
			await router.push(link)
		}
	} catch (err) {
		console.error('Failed to get random project:', err)
	} finally {
		isPickingRandom.value = false
	}
}

const {
	isTranslated: isSearchTranslated,
	isTranslating: isSearchTranslating,
	toggleSearchTranslation,
	translateNewHits,
} = useSearchTranslation()

async function handleToggleSearchTranslation() {
	if (isSearchTranslated.value) {
		await toggleSearchTranslation(view.hits.value)
		view.setHitsOverride(null)
		return
	}
	const targetHits = view.rawHits.value
	const updated = await toggleSearchTranslation(targetHits)
	if (isSearchTranslated.value && view.rawHits.value === targetHits) {
		view.setHitsOverride(updated)
	}
}

watch(
	() => view.rawHits.value,
	async (newHits) => {
		if (!isSearchTranslated.value || !newHits.length) return
		const updated = await translateNewHits(newHits)
		if (isSearchTranslated.value && view.rawHits.value === newHits) {
			view.setHitsOverride(updated)
		}
	},
	{ immediate: true },
)

const messages = defineMessages({
	translatePage: {
		id: 'browse.translate-page',
		defaultMessage: 'Translate this page',
	},
	showOriginal: {
		id: 'browse.show-original',
		defaultMessage: 'Show original',
	},
	randomProject: {
		id: 'browse.random-project',
		defaultMessage: 'Случайный проект (Мне повезёт!)',
	},
	searchPlaceholder: {
		id: 'browse.search.placeholder',
		defaultMessage: 'Search {projectType}...',
	},
	resultsPerPage: {
		id: 'browse.results-per-page',
		defaultMessage: 'Results per page',
	},
	resultsPerPageCurrent: {
		id: 'browse.results-per-page.current',
		defaultMessage: 'Results per page: {count}',
	},
	viewPrefix: {
		id: 'browse.view-prefix',
		defaultMessage: 'View:',
	},
	sortCurrent: {
		id: 'browse.sort.current',
		defaultMessage: 'Sort: {mode}',
	},
	filterResults: {
		id: 'browse.filter-results',
		defaultMessage: 'Filter results...',
	},
	changeDisplayMode: {
		id: 'browse.change-display-mode',
		defaultMessage: 'Change display mode',
	},
	linkOverridingPreferences: {
		id: 'browse.advanced-filters.link-overriding-preferences',
		defaultMessage: "This link's filters differ from your saved advanced exclusions",
	},
	applySavedPreferences: {
		id: 'browse.advanced-filters.apply-saved-preferences',
		defaultMessage: 'Apply saved preferences',
	},
})

function hrefPath(href: string) {
	return decodeURIComponent(href.split('?')[0])
}

const projectTypeTabs = computed<ToolbarTab[]>(() =>
	(ctx.projectTypes?.value ?? [])
		.filter((link) => link.shown ?? true)
		.map((link) => ({ value: hrefPath(link.href), label: link.label, to: link.href })),
)

const activeProjectTypeTab = computed(() => {
	const path = decodeURIComponent(route.path)
	return projectTypeTabs.value.find((tab) => path === tab.value || path.startsWith(`${tab.value}/`))
		?.value
})

const sortOptions = computed<SelectMenuOption[]>(() =>
	view.sortTypes.value.map((sortType) => ({ value: sortType.name, label: sortType.display })),
)

const sortName = computed<string>({
	get: () => view.sort.value.name,
	set: (name) => {
		const sortType = view.sortTypes.value.find((candidate) => candidate.name === name)
		if (sortType) view.sort.value = sortType
	},
})

const maxResultsOptions = computed<SelectMenuOption<number>[]>(() =>
	view.maxResultsOptions.value.map((count) => ({ value: count, label: String(count) })),
)

const sortComboboxOptions = computed<ComboboxOption<SortType>[]>(() =>
	view.sortTypes.value.map((sortType) => ({ value: sortType, label: sortType.display })),
)

const maxResultsComboboxOptions = computed<ComboboxOption<number>[]>(() =>
	view.maxResultsOptions.value.map((count) => ({
		value: count,
		label: formatMessage(commonMessages.itemCountLabel, { count }),
	})),
)

const displayModeIcon = computed(() => {
	const mode = ctx.display?.mode.value
	return mode === 'grid' ? GridIcon : mode === 'gallery' ? ImageIcon : ListIcon
})

const searchPlaceholder = computed(() =>
	formatMessage(messages.searchPlaceholder, {
		projectType: formatProjectTypeSentence(formatMessage, ctx.projectType.value, 2),
	}),
)
</script>

<template>
	<div class="flex flex-col gap-4">
		<div class="flex min-w-0 items-center justify-between gap-3">
			<ToolbarTabs
				v-if="projectTypeTabs.length > 1"
				:model-value="activeProjectTypeTab"
				:tabs="projectTypeTabs"
				:label="formatMessage(browseMessages.projectTypes)"
				replace
				class="min-w-0 self-start"
			/>
			<div class="ml-auto flex shrink-0 items-center gap-2">
				<ButtonStyled circular size="standard" color="standard">
					<button
						v-tooltip="formatMessage(messages.randomProject)"
						:aria-label="formatMessage(messages.randomProject)"
						:disabled="isPickingRandom || view.loading.value || (view.totalHits.value === 0 && view.hits.value.length === 0)"
						class="!p-0 flex items-center justify-center"
						@click="handleRandomProject"
					>
						<SpinnerIcon v-if="isPickingRandom" class="size-5 animate-spin" />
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
							class="size-5"
						>
							<path stroke="none" d="M0 0h24v24H0z" fill="none" />
							<rect x="3" y="3" width="18" height="18" rx="3" />
							<circle cx="8.5" cy="8.5" r="1" fill="currentColor" />
							<circle cx="15.5" cy="8.5" r="1" fill="currentColor" />
							<circle cx="8.5" cy="15.5" r="1" fill="currentColor" />
							<circle cx="15.5" cy="15.5" r="1" fill="currentColor" />
							<circle cx="12" cy="12" r="1" fill="currentColor" />
						</svg>
					</button>
				</ButtonStyled>
				<ButtonStyled circular size="standard" :color="isSearchTranslated ? 'brand' : 'standard'">
					<button
						v-tooltip="
							isSearchTranslated
								? formatMessage(messages.showOriginal)
								: formatMessage(messages.translatePage)
						"
						:aria-label="
							isSearchTranslated
								? formatMessage(messages.showOriginal)
								: formatMessage(messages.translatePage)
						"
						:disabled="isSearchTranslating"
						class="!p-0 flex items-center justify-center"
						@click="handleToggleSearchTranslation"
					>
						<SpinnerIcon v-if="isSearchTranslating" class="size-5 animate-spin" />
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
							<path d="M10 8.5c0 2.286 -2 4.5 -3.5 4.5s-2.5 -1.135 -2.5 -2c0 -2 1 -3 3 -3s5 .57 5 2.857c0 1.524 -.667 2.571 -2 3.143" />
							<path d="M12 20l4 -9l4 9" />
							<path d="M19.1 18h-6.2" />
						</svg>
					</button>
				</ButtonStyled>
			</div>
		</div>

		<div v-if="stacked" class="flex flex-col gap-2">
			<div class="flex flex-col gap-4">
				<Input
					v-model="view.query.value"
					:icon="SearchIcon"
					type="text"
					autocomplete="off"
					:spellcheck="false"
					:maxlength="MAX_SEARCH_QUERY_LENGTH"
					:placeholder="searchPlaceholder"
					clearable
					wrapper-class="w-full"
					size="large"
					@clear="view.clearSearch()"
				/>

				<div class="flex flex-wrap items-center gap-2">
					<Combobox
						v-model="view.sort.value"
						:options="sortComboboxOptions"
						trigger-type="base"
						class="!w-[16rem] min-w-max max-w-full flex-grow md:flex-grow-0"
					>
						<template #prefix>
							<span class="font-semibold text-primary">
								{{ formatMessage(commonMessages.sortByLabel) }}
							</span>
						</template>
					</Combobox>

					<Combobox
						v-model="view.maxResults.value"
						:options="maxResultsComboboxOptions"
						trigger-type="base"
						class="!w-[11rem] min-w-max max-w-full flex-grow md:flex-grow-0"
					>
						<template #prefix>
							<span class="font-semibold text-primary">{{
								formatMessage(messages.viewPrefix)
							}}</span>
						</template>
					</Combobox>

					<Button
						v-if="ctx.filtersMenuOpen"
						class="lg:hidden"
						@click="ctx.filtersMenuOpen.value = true"
					>
						{{ formatMessage(messages.filterResults) }}
					</Button>

					<IconButton
						v-if="ctx.display"
						:label="formatMessage(messages.changeDisplayMode)"
						@click="ctx.display.cycle()"
					>
						<component :is="displayModeIcon" aria-hidden="true" />
					</IconButton>

					<Pagination
						:page="view.page.value"
						:count="view.pageCount.value"
						class="mx-auto sm:ml-auto sm:mr-0"
						@switch-page="view.setPage"
					/>
				</div>
			</div>
		</div>

		<ListToolbar
			v-else
			v-model:search="view.query.value"
			:search-placeholder="searchPlaceholder"
			:search-maxlength="MAX_SEARCH_QUERY_LENGTH"
			:page="view.page.value"
			:page-count="view.pageCount.value"
			@clear-search="view.clearSearch()"
			@switch-page="view.setPage"
		>
			<template #controls>
				<IconButton
					v-if="ctx.filtersMenuOpen"
					v-tooltip="formatMessage(messages.filterResults)"
					type="outlined"
					size="lg"
					class="lg:hidden"
					:label="formatMessage(messages.filterResults)"
					@click="ctx.filtersMenuOpen.value = true"
				>
					<FilterIcon aria-hidden="true" />
				</IconButton>

				<SelectMenu
					v-model="view.maxResults.value"
					:options="maxResultsOptions"
					:icon="ListOrderedIcon"
					:label="formatMessage(messages.resultsPerPageCurrent, { count: view.maxResults.value })"
					:tooltip="formatMessage(messages.resultsPerPage)"
				/>

				<SelectMenu
					v-model="sortName"
					:options="sortOptions"
					:icon="ArrowUpDownIcon"
					:label="formatMessage(messages.sortCurrent, { mode: view.sort.value.display })"
				/>

				<IconButton
					v-if="ctx.display"
					v-tooltip="formatMessage(messages.changeDisplayMode)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.changeDisplayMode)"
					@click="ctx.display.cycle()"
				>
					<component :is="displayModeIcon" aria-hidden="true" />
				</IconButton>
			</template>
		</ListToolbar>

		<Admonition
			v-if="view.linkOverridesAdvancedPrefs.value"
			type="info"
			:header="formatMessage(messages.linkOverridingPreferences)"
			inline-actions
			center-content
		>
			<template #actions>
				<Button type="colored" color="blue" @click="view.applySavedAdvancedPrefs()">
					<RotateCounterClockwiseIcon aria-hidden="true" />
					{{ formatMessage(messages.applySavedPreferences) }}
				</Button>
			</template>
		</Admonition>
	</div>
</template>
