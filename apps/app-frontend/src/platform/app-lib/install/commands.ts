import { install_job_support_details } from '@/helpers/install'

export interface InstallJobSupportDetails {
	details: string
	finished_modified: number | null
}

const pasteUrlCache = new Map<string, string>()

export async function getInstallJobSupportDetails(
	jobId: string,
): Promise<InstallJobSupportDetails> {
	const details = await install_job_support_details(jobId)
	return {
		details: typeof details === 'string' ? details : JSON.stringify(details),
		finished_modified: null,
	}
}

export async function getInstallJobSupportPasteUrl(jobId: string): Promise<string | null> {
	return pasteUrlCache.get(jobId) ?? null
}

export async function setInstallJobSupportPasteUrl(
	jobId: string,
	url: string,
	_finishedModified: number,
): Promise<void> {
	pasteUrlCache.set(jobId, url)
}
