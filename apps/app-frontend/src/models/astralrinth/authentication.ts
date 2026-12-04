import { ExternalIcon, KeyIcon } from '@modrinth/assets'
import { invoke } from '@tauri-apps/api/core'
import type { Component } from 'vue'
import { ref } from 'vue'

export type ExternalAuthProvider = {
	id: string
	icon: Component
	libraryReleaseUrl: string
	name: string
}

type ExternalAuthLibraryState = {
	providerId: string
	selectedAssetName: string | null
	localAssetNames: string[]
}

type ExternalAuthProviderMetadata = {
	id: string
	displayName: string
	icon: string
	libraryReleaseUrl: string
}

type AuthlibInjectorReleaseAsset = {
	name: string
	downloadUrl: string
}

type ExternalAuthLibraryCatalogEntry = {
	provider: ExternalAuthProvider
	assetNames: string[] | null
}

const externalAuthProviderIcons: Record<string, Component> = {
	elyby: KeyIcon,
	offline: ExternalIcon,
}

export const externalAuthProviders = ref<ExternalAuthProvider[]>([])

let providerLoad: Promise<ExternalAuthProvider[]> | undefined
let externalAuthLibraryCatalog: ExternalAuthLibraryCatalogEntry[] | undefined
let cachedReleases: AuthlibInjectorReleaseAsset[] = []
let externalAuthLibraryCatalogNextRefreshAt = 0

const externalAuthLibraryCatalogRefreshCooldownMs = 30_000

export async function loadExternalAuthProviders(): Promise<ExternalAuthProvider[]> {
	if (externalAuthProviders.value.length > 0) {
		return externalAuthProviders.value
	}

	const load =
		providerLoad ??
		invoke<ExternalAuthProviderMetadata[]>('plugin:auth|get_external_auth_providers').then(
			(providers) => {
				externalAuthProviders.value = providers.map((provider) => ({
					id: provider.id,
					icon: externalAuthProviderIcons[provider.icon] ?? ExternalIcon,
					libraryReleaseUrl: provider.libraryReleaseUrl,
					name: provider.displayName,
				}))
				return externalAuthProviders.value
			},
		)
	providerLoad = load

	try {
		return await load
	} finally {
		if (providerLoad === load) {
			providerLoad = undefined
		}
	}
}

export function getExternalAuthLibraryCatalogRefreshCooldown(): number {
	return Math.max(0, externalAuthLibraryCatalogNextRefreshAt - Date.now())
}

export async function loadExternalAuthLibraryCatalog(
	forceRefresh = false,
): Promise<ExternalAuthLibraryCatalogEntry[]> {
	if (!forceRefresh && externalAuthLibraryCatalog) {
		return externalAuthLibraryCatalog
	}

	const providers = await loadExternalAuthProviders()
	if (forceRefresh) {
		externalAuthLibraryCatalogNextRefreshAt =
			Date.now() + externalAuthLibraryCatalogRefreshCooldownMs
	}

	let assetNames: string[] | null = null
	try {
		const releases = await invoke<AuthlibInjectorReleaseAsset[]>(
			'plugin:auth|list_authlib_injector_releases',
		)
		cachedReleases = releases
		assetNames = releases.map((r) => r.name)
	} catch {
		assetNames = null
	}

	externalAuthLibraryCatalog = providers.map((provider) => ({
		provider,
		assetNames,
	}))
	return externalAuthLibraryCatalog
}

export async function getExternalAuthLibraryStates(): Promise<ExternalAuthLibraryState[]> {
	return await invoke<ExternalAuthLibraryState[]>('plugin:auth|get_external_auth_library_states')
}

export async function selectExternalAuthLibrary(
	providerId: string,
	assetName: string | null,
): Promise<void> {
	await invoke('plugin:auth|select_external_auth_library', {
		providerId,
		assetName,
	})
}

export async function installExternalAuthLibrary(
	providerId: string,
	assetName: string,
): Promise<void> {
	let asset = cachedReleases.find((r) => r.name === assetName)
	if (!asset) {
		const releases = await invoke<AuthlibInjectorReleaseAsset[]>(
			'plugin:auth|list_authlib_injector_releases',
		)
		cachedReleases = releases
		asset = releases.find((r) => r.name === assetName)
	}
	if (!asset) {
		throw new Error(`Could not find download URL for ${assetName}`)
	}

	await invoke('plugin:auth|install_external_auth_library', {
		providerId,
		assetName,
		downloadUrl: asset.downloadUrl,
	})
}
