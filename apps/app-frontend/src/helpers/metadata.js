import { invoke } from '@tauri-apps/api/core'

/// Gets the game versions from daedalus
// Returns a VersionManifest
export async function get_game_versions() {
	return await invoke('plugin:metadata|metadata_get_game_versions')
}

// Gets the given loader versions from daedalus
// Returns Manifest
export async function get_loader_versions(loader) {
	if (loader === 'bedrock') {
		const versions = await invoke('plugin:bedrock|fetch_bedrock_versions').catch(() => [])
		return {
			gameVersions: versions.map((v) => ({
				id: v.version,
				stable: !v.is_preview,
				loaders: [{ id: v.version, stable: !v.is_preview }],
			})),
		}
	}
	if (loader === 'horizon') {
		const versions = await invoke('plugin:bedrock|fetch_horizon_versions').catch(() => [])
		const list = versions.length
			? versions
			: [
					{
						id: 'nightly-2026-11-22-f1bb66f',
						label: 'Nightly 2026-11-22 · f1bb66f (Mirror / Native SDK)',
						game_version: '26.3',
						stable: true,
					},
				]
		return {
			gameVersions: [
				{
					id: '26.3',
					stable: true,
					loaders: list.map((v) => ({
						id: v.id,
						label: v.label,
						stable: v.stable,
					})),
				},
			],
		}
	}
	return await invoke('plugin:metadata|metadata_get_loader_versions', { loader })
}
