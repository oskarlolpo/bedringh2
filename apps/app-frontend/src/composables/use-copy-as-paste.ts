export function useCopyAsPaste() {
	return async function copyAsPaste(content: string): Promise<string | null> {
		let url: string | null = null
		try {
			const response = await fetch('https://paste.modrinth.com/post', {
				method: 'POST',
				headers: {
					'Content-Type': 'text/plain; charset=utf-8',
				},
				body: content,
			})
			if (response.ok) {
				const data = (await response.json()) as { key?: string }
				if (data?.key) {
					url = `https://paste.modrinth.com/${data.key}`
				}
			}
		} catch (error) {
			console.error('Failed to upload to paste.modrinth.com, copying raw text instead', error)
		}
		await navigator.clipboard.writeText(url ?? content)
		return url
	}
}
