<script setup lang="ts">
import { Button } from '@modrinth/ui'
import { onErrorCaptured, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

const route = useRoute()
const router = useRouter()

const error = ref<unknown>(null)
const epoch = ref(0)

const emit = defineEmits<{
	error: [err: unknown]
}>()

onErrorCaptured((err) => {
	console.error('[RouteErrorBoundary] Route render error caught:', err)
	error.value = err
	emit('error', err)
	return false
})

watch(
	() => route.fullPath,
	() => {
		if (error.value !== null) {
			error.value = null
			epoch.value += 1
		}
	},
)

function retry() {
	error.value = null
	epoch.value += 1
}

function goHome() {
	error.value = null
	epoch.value += 1
	void router.push('/')
}

function errorMessage(): string {
	const err = error.value
	if (err instanceof Error) return err.message || err.name
	return String(err ?? 'Unknown error')
}
</script>

<template>
	<div
		v-if="error !== null"
		class="flex w-full flex-col items-center justify-center gap-4 p-8 text-center"
	>
		<div
			class="flex max-w-lg flex-col items-center gap-3 rounded-2xl border border-surface-5 bg-surface-2 p-6 shadow-card"
		>
			<h2 class="m-0 text-xl font-bold text-contrast">Ошибка загрузки страницы</h2>
			<p class="m-0 break-words text-sm text-secondary">{{ errorMessage() }}</p>
			<div class="mt-1 flex items-center gap-2">
				<Button type="colored" color="brand" @click="retry">Повторить</Button>
				<Button type="base" @click="goHome">На главную</Button>
			</div>
		</div>
	</div>
	<div v-else :key="epoch" class="contents">
		<slot />
	</div>
</template>
