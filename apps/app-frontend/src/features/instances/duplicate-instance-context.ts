import { inject, type InjectionKey } from 'vue'

import type { GameInstance } from '@/helpers/types'

export const openDuplicateInstanceModalKey: InjectionKey<(instance: GameInstance) => void> = Symbol(
	'openDuplicateInstanceModal',
)

export function injectDuplicateInstanceModal() {
	return inject(openDuplicateInstanceModalKey, undefined)
}
