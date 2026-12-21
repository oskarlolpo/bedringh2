<template>
	<ReadyTransition :pending="loading">
		<div class="flex flex-col gap-2">
			<div
				v-if="
					instance?.loader?.toLowerCase() === 'horizon' &&
					horizonNativeStatus &&
					horizonNativeStatus.state !== 'none'
				"
				class="flex items-center justify-end gap-3"
			>
				<span class="flex items-center gap-1.5 text-xs font-medium text-secondary">
					<span
						class="h-2 w-2 rounded-full"
						:class="horizonNativeStatus.state === 'up_to_date' ? 'bg-green' : 'bg-orange'"
					/>
					{{
						horizonNativeStatus.state === 'up_to_date'
							? 'Нативные моды собраны'
							: 'Нативные моды не собраны'
					}}
				</span>
				<ButtonStyled
					:color="horizonNativeStatus.state === 'up_to_date' ? 'standard' : 'brand'"
					:type="horizonNativeStatus.state === 'up_to_date' ? 'transparent' : 'standard'"
					size="small"
				>
					<button
						type="button"
						:disabled="buildingHorizonNative"
						@click="buildHorizonNativeMods"
					>
						{{
							buildingHorizonNative
								? 'Сборка...'
								: horizonNativeStatus.state === 'up_to_date'
									? 'Пересобрать'
									: 'Собрать моды'
						}}
					</button>
				</ButtonStyled>
			</div>
			<ContentPageLayout :highlighted-item-id="highlightedItemId">
			<template #modals="{ switchVersion }">
				<SyncedContentModal ref="syncedContentModal" />
				<UnknownFileWarningModal
					ref="unknownFileWarningModal"
					mode="mod"
					:file-name="unknownFileName"
					:offer-sandbox="offerSandbox"
					@cancel="resolveUnknownFileWarning(false)"
					@continue="handleUnknownFileContinue"
					@sandbox="handleUnknownFileSandbox"
				/>
				<ManagedContentModal
					ref="managedContentModal"
					:header="managedContentModalHeader"
					:source-name="managed?.card.manager.name"
					:source-icon-url="managed?.card.manager.iconUrl"
					:enable-toggle="!isServerInstance && !isSharedMember && !isContentLocked"
					:action-disabled="isBlocking || isInstanceBusy"
					override-files
					:get-overflow-options="menu"
					:switch-version="
						isServerInstance || isSharedMember || isContentLocked ? undefined : switchVersion
					"
					@update:enabled="toggleManagedItem"
					@bulk:enable="(items) => toggleManagedItems(items, true)"
					@bulk:disable="(items) => toggleManagedItems(items, false)"
				/>
				<ConfirmDisableModal
					ref="managedDisableConfirmModal"
					:count="pendingManagedDisableItems.length"
					item-type="project"
					:warning="policy.disableWarning(pendingManagedDisableItems)"
					:action-disabled="isInstanceBusy"
					@disable="confirmManagedDisable"
				/>
				<ExportModal
					v-if="installedItems.length > 0 && !instance.quarantined"
					ref="exportModal"
					:instance="instance"
				/>
			</template>
		</ContentPageLayout>
		</div>
	</ReadyTransition>
</template>

<script setup lang="ts">
import {
	ButtonStyled,
	ConfirmDisableModal,
	ContentPageLayout,
	ManagedContentModal,
	provideContentManager,
	ReadyTransition,
	UnknownFileWarningModal,
} from '@modrinth/ui'
import { ref } from 'vue'

import ExportModal from '@/components/ui/ExportModal.vue'
import SyncedContentModal from '@/components/ui/instance/SyncedContentModal.vue'
import { useInstanceContentManager } from '@/features/instances/content/use-instance-content-manager'

const {
	context,
	instance,
	installedItems,
	loading,
	highlightedItemId,
	isInstanceBusy,
	isContentLocked,
	isSharedMember,
	isServerInstance,
	isBlocking,
	policy,
	syncedContentModal,
	managedContentModal,
	managedState,
	upload,
	menu,
	horizonNativeStatus,
	buildingHorizonNative,
	buildHorizonNativeMods,
} = useInstanceContentManager()

provideContentManager(context)

const {
	managedDisableConfirmModal,
	pendingManagedDisableItems,
	managed,
	managedContentModalHeader,
	toggleManagedItem,
	toggleManagedItems,
	confirmManagedDisable,
} = managedState

const {
	unknownFileWarningModal,
	unknownFileName,
	offerSandbox,
	resolveUnknownFileWarning,
	handleUnknownFileContinue,
	handleUnknownFileSandbox,
} = upload

const exportModal = ref(null)
</script>
