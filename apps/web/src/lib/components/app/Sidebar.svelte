<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import PanelLeftClose from '@lucide/svelte/icons/panel-left-close';
	import PanelLeftOpen from '@lucide/svelte/icons/panel-left-open';
	import X from '@lucide/svelte/icons/x';
	import type { SessionUser } from '#lib/server/pocketbase.js';
	import { carriesKeyword, initials, menuIcon } from './nav.js';

	let {
		user,
		keywordQuery,
		collapsed,
		mobileOpen,
		onToggleCollapse,
		onCloseMobile
	}: {
		user: SessionUser;
		keywordQuery: string;
		collapsed: boolean;
		mobileOpen: boolean;
		onToggleCollapse: () => void;
		onCloseMobile: () => void;
	} = $props();

	const groups = $derived(
		Object.entries(
			user.menus.reduce<Record<string, SessionUser['menus']>>((acc, m) => {
				(acc[m.group || 'Menu'] ??= []).push(m);
				return acc;
			}, {})
		)
	);
	// Label disembunyikan hanya di desktop saat diciutkan; drawer mobile selalu lengkap.
	const hideLabel = $derived(collapsed ? 'md:sr-only' : '');
</script>

<aside
	id="app-sidebar"
	aria-label="Navigasi aplikasi"
	class="nd-glass fixed inset-y-3 left-3 z-50 flex w-[248px] flex-col rounded-[20px] transition-[width,translate] duration-200 ease-out
	{collapsed ? 'md:w-[72px]' : 'md:w-[240px]'}
	{mobileOpen ? 'translate-x-0' : 'max-md:-translate-x-[calc(100%+1rem)]'}"
>
	<div class="flex h-16 items-center gap-3 px-4 {collapsed ? 'md:justify-center md:px-0' : ''}">
		<a
			href={resolve('/app')}
			class="flex min-w-0 items-center gap-2.5 rounded-lg"
			aria-label="Nuradata 360 — ringkasan"
		>
			<span
				class="grid size-9 shrink-0 place-items-center rounded-[11px] bg-primary text-on-primary shadow-sm"
			>
				<svg viewBox="0 0 32 32" class="size-6" aria-hidden="true">
					<circle
						cx="16"
						cy="16"
						r="11"
						fill="none"
						stroke="currentColor"
						stroke-width="2.4"
						stroke-dasharray="56 14"
						stroke-linecap="round"
						transform="rotate(-50 16 16)"
					/>
					<circle cx="16" cy="16" r="4" fill="currentColor" opacity=".55" />
					<circle cx="25.4" cy="8.4" r="2.6" fill="currentColor" />
				</svg>
			</span>
			<span class="truncate text-[15px] font-bold tracking-[0.02em] uppercase {hideLabel}">
				Nuradata <span class="font-medium text-muted">360</span>
			</span>
		</a>
		<button
			type="button"
			class="nd-btn nd-btn-quiet ml-auto size-9 px-0 md:hidden"
			aria-label="Tutup menu"
			onclick={onCloseMobile}
		>
			<X size={18} strokeWidth={1.75} />
		</button>
	</div>

	<nav class="min-h-0 flex-1 overflow-y-auto px-3 pb-3" aria-label="Menu aplikasi">
		{#each groups as [group, items], gi (group)}
			{#if collapsed}
				<div class="max-md:hidden {gi ? 'mx-3 my-3 border-t border-line' : 'h-2'}"></div>
			{/if}
			<p
				class="px-3 pt-4 pb-1.5 text-[11px] font-semibold tracking-[0.08em] text-muted uppercase {collapsed
					? 'md:hidden'
					: ''}"
			>
				{group}
			</p>
			<ul class="space-y-0.5">
				{#each items as m (m.key)}
					{@const current = page.url.pathname === m.path}
					{@const active =
						current ||
						(m.key === 'dashboard.entities' && page.url.pathname.startsWith(m.path + '/'))}
					{@const Icon = menuIcon(m.key)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- path berasal dari data menu RBAC -->
						<a
							href={carriesKeyword(m.key) ? m.path + keywordQuery : m.path}
							aria-current={current ? 'page' : undefined}
							title={collapsed ? m.label : undefined}
							onclick={onCloseMobile}
							class="flex h-10 items-center gap-3 rounded-[11px] border px-3 text-[13.5px] font-medium transition-colors duration-150
							{collapsed ? 'md:justify-center md:px-0' : ''}
							{active
								? 'border-line bg-raised text-primary'
								: 'border-transparent text-muted hover:bg-raised hover:text-fg'}"
						>
							<Icon size={18} strokeWidth={1.75} class="shrink-0" aria-hidden="true" />
							<span class="truncate {hideLabel}">{m.label}</span>
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>
		{/each}
	</nav>

	<div class="space-y-2 border-t border-line p-3">
		<button
			type="button"
			class="nd-btn nd-btn-quiet h-9 w-full justify-start px-3 font-medium max-md:hidden {collapsed
				? 'justify-center px-0'
				: ''}"
			aria-expanded={!collapsed}
			aria-controls="app-sidebar"
			onclick={onToggleCollapse}
			title={collapsed ? 'Lebarkan sidebar' : undefined}
		>
			{#if collapsed}
				<PanelLeftOpen size={18} strokeWidth={1.75} aria-hidden="true" />
				<span class="sr-only">Lebarkan sidebar</span>
			{:else}
				<PanelLeftClose size={18} strokeWidth={1.75} aria-hidden="true" />
				Ciutkan
			{/if}
		</button>
		<div
			class="flex items-center gap-3 rounded-[12px] border border-line bg-raised p-2 {collapsed
				? 'md:justify-center md:border-transparent md:bg-transparent md:p-0'
				: ''}"
			title={collapsed ? `${user.name || user.email} · ${user.roleName}` : undefined}
		>
			<span
				class="grid size-8 shrink-0 place-items-center rounded-[10px] bg-primary text-[12px] font-bold text-on-primary"
				aria-hidden="true"
			>
				{initials(user.name, user.email)}
			</span>
			<span class="min-w-0 {hideLabel}">
				<span class="block truncate text-[13px] font-semibold">{user.name || user.email}</span>
				<span class="block truncate text-[12px] text-muted">{user.roleName}</span>
			</span>
		</div>
	</div>
</aside>

{#if mobileOpen}
	<button
		type="button"
		class="fixed inset-0 z-40 bg-scrim md:hidden"
		aria-label="Tutup menu"
		tabindex="-1"
		onclick={onCloseMobile}
	></button>
{/if}
