import { createRouter, createWebHistory } from 'vue-router'

import { get as getInstance } from '@/helpers/instance'
import * as Hosting from '@/pages/hosting/manage'
import * as Pages from '@/pages'
import * as Instance from '@/pages/instance'
import * as Library from '@/pages/library'
import * as Project from '@/pages/project'

/**
 * Configures application routing. Add page to pages/index and then add to route table here.
 */
export default new createRouter({
	history: createWebHistory(),
	routes: [
		{
			path: '/',
			name: 'Home',
			component: () => import('@/features/library/pages/library-page/index.vue'),
			meta: {
				manualScroll: true,
			},
		},
		{
			path: '/servers/library',
			name: 'ServerLibrary',
			component: Pages.ServersLibrary,
		},
		{
			path: '/servers',
			redirect: '/servers/library',
		},
		{
			path: '/server/:id',
			name: 'ServerView',
			component: () => import('@/pages/ServerView.vue'),
		},
		{
			path: '/hosting/manage/:id',
			name: 'ServerManage',
			component: Hosting.Index,
			children: [
				{
					path: '',
					name: 'ServerManageOverview',
					component: Hosting.Overview,
				},
				{
					path: 'content',
					name: 'ServerManageContent',
					component: Hosting.Content,
				},
				{
					path: 'files',
					name: 'ServerManageFiles',
					component: Hosting.Files,
				},
				{
					path: 'backups',
					name: 'ServerManageBackups',
					component: Hosting.Backups,
				},
				{
					path: 'access',
					name: 'ServerManageAccess',
					component: Hosting.Access,
				},
			],
		},
		{
			path: '/browse/:projectType',
			name: 'Discover content',
			component: () => import('@/features/browse/pages/BrowsePage.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/browse/bedrock/:projectType',
			name: 'Discover Bedrock content',
			component: Pages.BrowseBedrock,
		},
		{
			path: '/browse/horizon/:projectType',
			name: 'Discover Horizon content',
			component: Pages.BrowseHorizon,
		},
		{
			path: '/horizon-mod/:id',
			name: 'Horizon Mod',
			component: Pages.HorizonProject,
		},
		{
			path: '/skins',
			name: 'Skin selector',
			component: Pages.Skins,
		},
		{
			path: '/screenshots',
			name: 'Screenshots',
			component: Pages.Screenshots,
		},
		{
			path: '/user/:user/:projectType?',
			name: 'User',
			component: Pages.User,
		},
		{
			path: '/library',
			name: 'Library',
			component: Library.Index,
			children: [
				{
					path: '',
					name: 'Overview',
					component: Library.Overview,
				},
				{
					path: 'downloaded',
					name: 'Downloaded',
					component: Library.Downloaded,
				},
				{
					path: 'modpacks',
					name: 'Modpacks',
					component: Library.Modpacks,
				},
				{
					path: 'servers',
					name: 'LibraryServers',
					component: Library.Servers,
				},
				{
					path: 'custom',
					name: 'Custom',
					component: Library.Custom,
				},
			],
		},
		{
			path: '/:projectType(mod|plugin|datapack|resourcepack|shader|modpack)/:id/:rest(.*)*',
			redirect: (to) => {
				const rest = to.params.rest ? `/${[].concat(to.params.rest).join('/')}` : ''
				return `/project/${to.params.id}${rest}${to.hash}`
			},
		},
		{
			path: '/project/:id',
			name: 'Project',
			component: Project.Index,
			props: true,
			children: [
				{
					path: '',
					name: 'Description',
					component: Project.Description,
				},
				{
					path: 'versions',
					name: 'Versions',
					component: Project.Versions,
				},
				{
					path: 'version/:version',
					name: 'Version',
					component: Project.Version,
					props: true,
				},
				{
					path: 'gallery',
					name: 'Gallery',
					component: Project.Gallery,
				},
			],
		},
		{
			path: '/instance/:id',
			name: 'Instance',
			component: Instance.Index,
			children: [
				{
					path: 'worlds',
					name: 'InstanceWorlds',
					component: () => import('@/features/instances/pages/quickplay-page/index.vue'),
				},
				{
					path: 'servers',
					name: 'InstanceBedrockServers',
					component: Instance.BedrockServers,
				},
				{
					path: 'share',
					name: 'InstanceShare',
					component: Instance.Share,
				},
				{
					path: '',
					name: 'InstanceContent',
					component: () => import('@/features/instances/pages/ContentPage.vue'),
					meta: {
						saveScroll: true,
					},
					async beforeEnter(to) {
						try {
							const instance = await getInstance(to.params.id)
							if (instance?.loader?.toLowerCase() === 'bedrock') {
								return {
									path: `/instance/${encodeURIComponent(to.params.id)}/content`,
									replace: true,
								}
							}
						} catch {
							// If we can't determine the loader, fall through to default
						}
						return true
					},
				},
				{
					path: 'projects/:type',
					name: 'InstanceContentFilter',
					component: () => import('@/features/instances/pages/ContentPage.vue'),
					meta: {
						saveScroll: true,
					},
				},
				{
					path: 'files',
					name: 'InstanceFiles',
					component: Instance.Files,
				},
				{
					path: 'screenshots',
					name: 'InstanceScreenshots',
					component: Instance.Screenshots,
				},
				{
					path: 'logs',
					name: 'InstanceLogs',
					component: Instance.Logs,
					meta: {
						renderMode: 'fixed',
					},
				},
				{
					path: 'content',
					name: 'BedrockContent',
					component: Instance.BedrockContent,
				},
			],
		},
	],
	linkActiveClass: 'router-link-active',
	linkExactActiveClass: 'router-link-exact-active',
	scrollBehavior(to, from) {
		if (to.path === from.path) return
		document.querySelector('.app-viewport')?.scrollTo(0, 0)
		return {
			el: '.app-viewport',
			top: 0,
		}
	},
})
