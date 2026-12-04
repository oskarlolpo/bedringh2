import { prepareThemeColorTransition } from '@modrinth/ui'
import { computed, reactive, ref, watch } from 'vue'

export const THEME_OPTIONS = ['dark', 'light', 'oled', 'retro', 'system'] as const
export const GLASS_LEVEL_OPTIONS = ['matte', 'standard', 'transparent'] as const
export type GlassLevel = (typeof GLASS_LEVEL_OPTIONS)[number]

export const DARK_THEMES = ['dark', 'oled', 'retro'] as const

export type ColorTheme = (typeof THEME_OPTIONS)[number]
export type DarkTheme = (typeof DARK_THEMES)[number]
type Theme = Exclude<ColorTheme, 'system'>
type NativeTheme = 'light' | 'dark'

const PREFERRED_THEME_KEY = 'modrinth-theme'
const PREFERRED_DARK_THEME_KEY = 'modrinth-preferred-dark-theme'
const GLASS_LEVEL_KEY = 'astralrinth-glass-level'
const ACCENT_COLOR_KEY = 'bedringh-accent-color'

export const ACCENT_COLOR_PRESETS = [
	{ id: 'green', label: 'Modrinth', hex: '#1bd96a' },
	{ id: 'blue', label: 'Blue', hex: '#3b82f6' },
	{ id: 'purple', label: 'Purple', hex: '#8b5cf6' },
	{ id: 'red', label: 'Red', hex: '#ef4444' },
	{ id: 'orange', label: 'Orange', hex: '#f97316' },
	{ id: 'pink', label: 'Pink', hex: '#ec4899' },
] as const

function loadAccentColor(): string {
	try {
		const stored = window.localStorage.getItem(ACCENT_COLOR_KEY)
		if (stored && /^#[0-9a-fA-F]{6}$/.test(stored)) {
			return stored
		}
	} catch {
		// ignore
	}
	return '#1bd96a'
}

function applyAccentColorToDom(hex: string): void {
	const root = document.documentElement
	if (hex.toLowerCase() === '#1bd96a') {
		root.style.removeProperty('--color-brand')
		root.style.removeProperty('--color-brand-highlight')
		root.style.removeProperty('--color-brand-shadow')
		return
	}
	root.style.setProperty('--color-brand', hex)
	root.style.setProperty('--color-brand-highlight', `${hex}40`)
	root.style.setProperty('--color-brand-shadow', `${hex}b3`)
}

export function isDarkTheme(theme: string): theme is DarkTheme {
	return (DARK_THEMES as readonly string[]).includes(theme)
}

function loadPreferredTheme(): ColorTheme {
	try {
		const stored = window.localStorage.getItem(PREFERRED_THEME_KEY)
		if (stored && (THEME_OPTIONS as readonly string[]).includes(stored)) {
			return stored as ColorTheme
		}
	} catch {
		// storage blocked or full
	}

	for (const option of THEME_OPTIONS) {
		if (option !== 'system' && document.documentElement.classList.contains(`${option}-mode`)) {
			return option
		}
	}

	return 'dark'
}

function loadPreferredDarkTheme(): DarkTheme {
	try {
		const stored = window.localStorage.getItem(PREFERRED_DARK_THEME_KEY)
		if (stored && isDarkTheme(stored)) {
			return stored
		}
	} catch {
		// storage blocked or full
	}

	return 'dark'
}

function loadGlassLevel(): GlassLevel {
	try {
		const stored = window.localStorage.getItem(GLASS_LEVEL_KEY)
		if (stored && (GLASS_LEVEL_OPTIONS as readonly string[]).includes(stored)) {
			return stored as GlassLevel
		}
	} catch {
		return 'standard'
	}

	return 'standard'
}

const preferred = ref<ColorTheme>(loadPreferredTheme())
const preview = ref<ColorTheme | null>(null)
const preferredDark = ref<DarkTheme>(loadPreferredDarkTheme())
const advancedRendering = ref(true)
const glassLevel = ref<GlassLevel>(loadGlassLevel())
const accentColor = ref<string>(loadAccentColor())
const syncAcrossDevices = ref(false)
const nativeThemeQuery = window.matchMedia('(prefers-color-scheme: dark)')
const native = ref<NativeTheme>(nativeThemeQuery.matches ? 'dark' : 'light')
const active = computed<Theme>(() => {
	const selectedTheme = preview.value ?? preferred.value
	if (selectedTheme !== 'system') {
		return selectedTheme
	}

	return native.value === 'light' ? 'light' : preferredDark.value
})

nativeThemeQuery.addEventListener('change', (event) => {
	native.value = event.matches ? 'dark' : 'light'
})

watch([preferred, preview], ([selectedPreferred, selectedPreview]) => {
	const selectedTheme = selectedPreview ?? selectedPreferred
	if (isDarkTheme(selectedTheme)) {
		preferredDark.value = selectedTheme
	}
})

watch(
	preferred,
	(theme) => {
		try {
			window.localStorage.setItem(PREFERRED_THEME_KEY, theme)
		} catch {
			// storage blocked or full
		}
	},
	{ immediate: true },
)

watch(glassLevel, (level) => {
	try {
		window.localStorage.setItem(GLASS_LEVEL_KEY, level)
	} catch {
		return
	}
})

watch(preferredDark, (theme) => {
	try {
		window.localStorage.setItem(PREFERRED_DARK_THEME_KEY, theme)
	} catch {
		// storage blocked or full
	}
})

watch(
	active,
	(theme, previousTheme) => {
		if (previousTheme && previousTheme !== theme) {
			prepareThemeColorTransition()
		}

		const html = document.documentElement
		for (const option of THEME_OPTIONS) {
			html.classList.remove(`${option}-mode`)
		}
		html.classList.add(`${theme}-mode`)
	},
	{ immediate: true },
)

function applyAccountAppearance(appearance: { auto: boolean; theme: string }): void {
	if (isDarkTheme(appearance.theme)) {
		preferredDark.value = appearance.theme
	}

	if (appearance.auto) {
		preferred.value = 'system'
		return
	}

	if ((THEME_OPTIONS as readonly string[]).includes(appearance.theme)) {
		preferred.value = appearance.theme as ColorTheme
	}
}

watch(
	accentColor,
	(hex) => {
		applyAccentColorToDom(hex)
		try {
			window.localStorage.setItem(ACCENT_COLOR_KEY, hex)
		} catch {
			// storage blocked or full
		}
	},
	{ immediate: true },
)

const theme = reactive({
	preferred,
	preview,
	preferredDark,
	active,
	native,
	syncAcrossDevices,
	advancedRendering,
	glassLevel,
	accentColor,
	options: THEME_OPTIONS,
	applyAccountAppearance,
})

export function useTheme() {
	return theme
}
