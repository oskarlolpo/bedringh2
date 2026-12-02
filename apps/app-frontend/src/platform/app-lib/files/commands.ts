import type { Channel } from '@tauri-apps/api/core'

export interface ExternalFileFilter {
	name: string
	extensions: string[]
}

export interface ExternalFileRequest {
	url: string
	headers: Record<string, string>
}

export interface ExternalFileProgress {
	stage: 'waiting' | 'downloading' | 'saving'
	downloadedBytes: number
	totalBytes: number | null
}

export interface ExternalFileError {
	message?: string
	statusCode?: number
}

export async function selectExternal(
	_filename: string,
	_filter: ExternalFileFilter | null,
): Promise<string | null> {
	return null
}

export async function saveExternal(
	_saveId: string,
	_request: ExternalFileRequest,
	_onProgress: Channel<ExternalFileProgress>,
): Promise<string> {
	throw new Error('External file download is not enabled in this build')
}

export async function releaseExternal(_saveId: string): Promise<void> {}
