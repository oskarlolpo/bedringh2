import {
	ClipboardCopyIcon,
	CopyIcon,
	EditIcon,
	ExternalIcon,
	FolderOpenIcon,
	MinusIcon,
	PaletteIcon,
	PlayIcon,
	SettingsIcon,
	StarIcon,
	StopCircleIcon,
	TrashIcon,
	UploadIcon,
} from '@modrinth/assets'
import {
	type ButtonMenuLeafOption,
	type ButtonMenuOption,
	defineMessages,
	injectFilePicker,
	injectNotificationManager,
	useVIntl,
} from '@modrinth/ui'
import { useMagicKeys } from '@vueuse/core'
import { computed } from 'vue'
import { useRouter } from 'vue-router'

import { injectDuplicateInstanceModal } from '@/features/instances/duplicate-instance-context'
import { toError } from '@/helpers/errors'
import { install_duplicate_instance } from '@/helpers/install'
import { edit, edit_icon, get_full_path } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'
import { createInstanceShortcut } from '@/helpers/utils.js'
import { FAVORITES_GROUP_ID } from '@/platform/app-lib/instance-groups/types'

const messages = defineMessages({
	play: { id: 'app.library.instance.action.play', defaultMessage: 'Play' },
	stop: { id: 'app.library.instance.action.stop', defaultMessage: 'Stop' },
	addToFavorites: {
		id: 'app.library.instance.action.add-to-favorites',
		defaultMessage: 'Add to favorites',
	},
	removeFromFavorites: {
		id: 'app.library.instance.action.remove-from-favorites',
		defaultMessage: 'Remove from favorites',
	},
	editIcon: {
		id: 'instance.settings.tabs.general.edit-icon',
		defaultMessage: 'Edit icon',
	},
	selectIcon: {
		id: 'instance.settings.tabs.general.edit-icon.select',
		defaultMessage: 'Select icon',
	},
	replaceIcon: {
		id: 'instance.settings.tabs.general.edit-icon.replace',
		defaultMessage: 'Replace icon',
	},
	createIcon: {
		id: 'instance.settings.tabs.general.edit-icon.create',
		defaultMessage: 'Create an icon',
	},
	editCreatedIcon: {
		id: 'instance.settings.tabs.general.edit-icon.edit-created',
		defaultMessage: 'Edit icon',
	},
	removeIcon: {
		id: 'instance.settings.tabs.general.edit-icon.remove',
		defaultMessage: 'Remove icon',
	},
	duplicateInstance: {
		id: 'app.library.instance.action.duplicate',
		defaultMessage: 'Duplicate',
	},
	createShortcut: {
		id: 'instance.action.create-shortcut',
		defaultMessage: 'Create shortcut',
	},
	shortcutCreated: {
		id: 'app.instance.shortcut.created',
		defaultMessage: 'Shortcut created',
	},
	shortcutCreationError: {
		id: 'app.instance.shortcut.creation-error',
		defaultMessage: 'Error creating shortcut',
	},
	settings: {
		id: 'app.library.instance.action.settings',
		defaultMessage: 'Settings',
	},
	delete: { id: 'app.library.instance.action.delete', defaultMessage: 'Delete' },
	openFolder: { id: 'app.library.instance.action.open-folder', defaultMessage: 'Open folder' },
	copyPath: { id: 'app.library.instance.action.copy-path', defaultMessage: 'Copy path' },
	removeFromGroup: {
		id: 'app.library.instance.action.remove-from-group',
		defaultMessage: 'Remove from group',
	},
})

export type InstanceMenuItem = {
	instance: GameInstance
	playing: boolean
	play: () => void | Promise<void>
	stop: () => void | Promise<void>
	openFolder: () => void | Promise<void>
}

export type InstanceMenuOptions = {
	removeFromGroupId?: string | null
	includePlayStop?: boolean
	includeFavorites?: boolean
	onEditCreatedIcon?: (instance: GameInstance) => void
	onDelete?: (instance: GameInstance) => void
}

export function useInstanceMenu() {
	const { formatMessage } = useVIntl()
	const { addNotification, handleError } = injectNotificationManager()
	const filePicker = injectFilePicker()
	const router = useRouter()
	const openDuplicateModal = injectDuplicateInstanceModal()
	const { shift } = useMagicKeys()
	const shiftHeld = computed(() => !!shift.value)

	const setInstanceGroups = async (instance: GameInstance, groupIds: string[]) =>
		await edit(instance.id, { group_ids: groupIds }).catch((error) =>
			handleError(toError(error)),
		)

	const copyInstancePath = async (instanceId: string) => {
		try {
			const fullPath = await get_full_path(instanceId)
			await navigator.clipboard.writeText(fullPath)
		} catch (error) {
			handleError(toError(error))
		}
	}

	const selectInstanceIcon = async (instance: GameInstance) => {
		const iconPath = (await filePicker.pickImage())?.path
		if (!iconPath) return

		try {
			await edit_icon(instance.id, iconPath)
		} catch (error) {
			handleError(toError(error))
		}
	}

	const removeInstanceIcon = async (instance: GameInstance) => {
		try {
			await edit_icon(instance.id, null)
		} catch (error) {
			handleError(toError(error))
		}
	}

	const buildInstanceIconOptions = (
		instance: GameInstance,
		onEditCreatedIcon?: (instance: GameInstance) => void,
	): ButtonMenuLeafOption[] => [
		{
			id: instance.icon_path ? 'replace_icon' : 'select_icon',
			label: formatMessage(instance.icon_path ? messages.replaceIcon : messages.selectIcon),
			icon: UploadIcon,
			action: () => void selectInstanceIcon(instance),
		},
		...(onEditCreatedIcon
			? [
					{
						id: instance.icon_config ? 'edit_created_icon' : 'create_icon',
						label: formatMessage(
							instance.icon_config ? messages.editCreatedIcon : messages.createIcon,
						),
						icon: PaletteIcon,
						action: () => onEditCreatedIcon(instance),
					} satisfies ButtonMenuLeafOption,
				]
			: []),
		{
			id: 'remove_icon',
			label: formatMessage(messages.removeIcon),
			icon: TrashIcon,
			shown: !!instance.icon_path,
			action: () => void removeInstanceIcon(instance),
		},
	]

	const getDuplicateOption = (instance: GameInstance): ButtonMenuLeafOption => ({
		id: 'duplicate',
		label: formatMessage(messages.duplicateInstance),
		icon: CopyIcon,
		disabled: instance.install_stage !== 'installed' || !!instance.quarantined,
		action: () => {
			if (openDuplicateModal) {
				openDuplicateModal(instance)
			} else {
				void install_duplicate_instance(instance.id).catch((error) => handleError(toError(error)))
			}
		},
	})

	const createShortcut = async (instance: GameInstance) => {
		if (instance.quarantined) return

		try {
			const shortcutPath = await createInstanceShortcut(instance.name, instance.id)
			if (!shortcutPath) return

			addNotification({
				type: 'success',
				title: formatMessage(messages.shortcutCreated),
			})
		} catch (error) {
			addNotification({
				type: 'error',
				title: formatMessage(messages.shortcutCreationError),
				text: error instanceof Error ? error.message : String(error),
			})
		}
	}

	const getCreateShortcutOption = (instance: GameInstance): ButtonMenuLeafOption => ({
		id: 'create-shortcut',
		label: formatMessage(messages.createShortcut),
		icon: ExternalIcon,
		shown: !instance.quarantined,
		action: () => void createShortcut(instance),
	})

	const getOpenFolderOption = (
		instanceId: string,
		openFolder: () => void | Promise<void>,
	): ButtonMenuLeafOption => ({
		id: 'open',
		label: formatMessage(shiftHeld.value ? messages.copyPath : messages.openFolder),
		icon: shiftHeld.value ? ClipboardCopyIcon : FolderOpenIcon,
		action: (event) => {
			if (event.shiftKey) {
				void copyInstancePath(instanceId)
				return
			}
			void openFolder()
		},
	})

	const getEditIconOption = (
		instance: GameInstance,
		onEditCreatedIcon?: (instance: GameInstance) => void,
	): ButtonMenuOption => ({
		type: 'submenu',
		id: 'edit_icon',
		label: formatMessage(messages.editIcon),
		icon: EditIcon,
		options: buildInstanceIconOptions(instance, onEditCreatedIcon),
	})

	const getInstanceSettingsOption = (instance: GameInstance): ButtonMenuLeafOption => ({
		id: 'instance-settings',
		label: formatMessage(messages.settings),
		icon: SettingsIcon,
		disabled: instance.install_stage.includes('installing'),
		action: () =>
			void router.push({
				path: `/instance/${encodeURIComponent(instance.id)}`,
				query: { settings: 'true' },
			}),
	})

	const getInstanceOptions = (
		item: InstanceMenuItem,
		{
			removeFromGroupId = null,
			includePlayStop = true,
			includeFavorites = false,
			onEditCreatedIcon,
			onDelete,
		}: InstanceMenuOptions = {},
	): ButtonMenuOption[] => {
		const isFavorite = item.instance.group_ids.includes(FAVORITES_GROUP_ID)
		const installing = item.instance.install_stage.includes('installing')

		const playStopOptions: ButtonMenuOption[] = includePlayStop
			? [
					{
						id: 'stop',
						label: formatMessage(messages.stop),
						icon: StopCircleIcon,
						shown: item.playing,
						tone: 'red',
						action: () => void item.stop(),
					},
					{
						id: 'play',
						label: formatMessage(messages.play),
						icon: PlayIcon,
						shown: !item.playing && !item.instance.quarantined,
						disabled: installing,
						tone: 'brand',
						action: () => void item.play(),
					},
				]
			: []

		const favoriteOptions: ButtonMenuOption[] = includeFavorites
			? [
					{
						id: isFavorite ? 'remove_from_favorites' : 'add_to_favorites',
						label: formatMessage(
							isFavorite ? messages.removeFromFavorites : messages.addToFavorites,
						),
						icon: StarIcon,
						action: () =>
							void setInstanceGroups(
								item.instance,
								isFavorite
									? item.instance.group_ids.filter((groupId) => groupId !== FAVORITES_GROUP_ID)
									: [...new Set([...item.instance.group_ids, FAVORITES_GROUP_ID])],
							),
					},
				]
			: []

		const leadingOptions = [...playStopOptions, ...favoriteOptions]

		return [
			...leadingOptions,
			{ type: 'divider', shown: leadingOptions.length > 0 },
			getOpenFolderOption(item.instance.id, () => item.openFolder()),
			getEditIconOption(item.instance, onEditCreatedIcon),
			getDuplicateOption(item.instance),
			getCreateShortcutOption(item.instance),
			getInstanceSettingsOption(item.instance),
			{
				id: 'remove_from_group',
				label: formatMessage(messages.removeFromGroup),
				icon: MinusIcon,
				shown: !!removeFromGroupId,
				action: () =>
					void setInstanceGroups(
						item.instance,
						item.instance.group_ids.filter((groupId) => groupId !== removeFromGroupId),
					),
			},
			...(onDelete
				? [
						{ type: 'divider' } as ButtonMenuOption,
						{
							id: 'delete',
							label: formatMessage(messages.delete),
							icon: TrashIcon,
							tone: 'red',
							hoverFilledOnly: true,
							action: () => onDelete(item.instance),
						} satisfies ButtonMenuLeafOption,
					]
				: []),
		]
	}

	return {
		getInstanceOptions,
		getDuplicateOption,
		getCreateShortcutOption,
		getOpenFolderOption,
		getEditIconOption,
		getInstanceSettingsOption,
	}
}
