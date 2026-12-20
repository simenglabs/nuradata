<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import PanelLeftClose from '@lucide/svelte/icons/panel-left-close';
	import PanelLeftOpen from '@lucide/svelte/icons/panel-left-open';
	import X from '@lucide/svelte/icons/x';
	import Lock from '@lucide/svelte/icons/lock';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import { nextTier, pbTime, STAFF_ROLES, tierOf } from '#lib/tiers.js';
	import type { SessionUser } from '#lib/server/pocketbase.js';
	import { carriesKeyword, initials, menuIcon } from './nav.js';

	type NavItem = SessionUser['menus'][number] & { tier?: string; locked?: boolean };

	let {
		user,
		lockedMenus = [],
		keywordQuery,
		collapsed,
		mobileOpen,
		onToggleCollapse,
		onCloseMobile
	}: {
		user: SessionUser;
		/** Menu yang belum termasuk paket pengguna; diarahkan ke halaman upgrade. */
		lockedMenus?: (SessionUser['menus'][number] & { tier: string })[];
		keywordQuery: string;
		collapsed: boolean;
		mobileOpen: boolean;
		onToggleCollapse: () => void;
		onCloseMobile: () => void;
	} = $props();

	const groups = $derived(
		Object.entries(
			[...user.menus, ...lockedMenus.map((m) => ({ ...m, locked: true }))]
				.sort((a, b) => a.order - b.order || a.label.localeCompare(b.label))
				.reduce<Record<string, NavItem[]>>((acc, m) => {
					(acc[m.group || 'Menu'] ??= []).push(m);
					return acc;
				}, {})
		)
	);
	const hrefOf = (m: NavItem) =>
		m.locked
			? `/app/upgrade?menu=${encodeURIComponent(m.key)}`
			: carriesKeyword(m.key)
				? m.path + keywordQuery
				: m.path;
	// Kartu upgrade: saran tier berikutnya, atau ajakan perpanjang bila paket hampir/sudah habis.
	const RENEW_WINDOW = 7 * 86_400_000;
	const upgrade = $derived.by(() => {
		if (STAFF_ROLES.includes(user.role)) return null;
		const current = tierOf(user.role);
		const until = pbTime(user.planUntil);
		const left = until - Date.now();
		if (user.planExpired) {
			return {
				title: 'Paket Anda berakhir',
				body: 'Akses kembali ke Free. Perpanjang untuk membuka lagi menu Anda.',
				cta: 'Perpanjang'
			};
		}
		if (current && current.slug !== 'user' && Number.isFinite(left) && left <= RENEW_WINDOW) {
			const days = Math.max(1, Math.ceil(left / 86_400_000));
			return {
				title: `${current.name} habis ${days} hari lagi`,
				body: 'Perpanjang sekarang agar akses tidak terputus.',
				cta: 'Perpanjang'
			};
		}
		const next = nextTier(user.role);
		if (!next) return null;
		return {
			title: `Upgrade ke ${next.name}`,
			body: next.tagline,
			cta: 'Lihat paket',
			current: current?.name
		};
	});
	// Label disembunyikan hanya di desktop saat diciutkan; drawer mobile selalu lengkap.
	const hideLabel = $derived(collapsed ? 'md:sr-only' : '');
</script>

<aside
	id="app-sidebar"
	aria-label="Navigasi aplikasi"
	class="nd-glass fixed inset-y-3 left-3 z-50 flex w-[248px] flex-col rounded-[20px] transition-[width,translate] duration-200 ease-out
	{collapsed ? 'md:w-[72px]' : 'md:w-[240px]'}
	{mobileOpen ? 'translate-x-0' : 'max-md:invisible max-md:-translate-x-[calc(100%+1rem)]'}"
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
					{@const active = page.url.pathname === m.path}
					{@const Icon = menuIcon(m.key)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- path berasal dari data menu RBAC -->
						<a
							href={hrefOf(m)}
							aria-current={active ? 'page' : undefined}
							title={collapsed
								? m.label + (m.locked ? ` (paket ${m.tier})` : '')
								: m.locked
									? `Tersedia di paket ${m.tier}`
									: undefined}
							onclick={onCloseMobile}
							class="flex h-10 items-center gap-3 rounded-[11px] border px-3 text-[13.5px] font-medium transition-colors duration-150
							{collapsed ? 'md:justify-center md:px-0' : ''}
							{active
								? 'border-line bg-raised text-primary'
								: 'border-transparent text-muted hover:bg-raised hover:text-fg'}
							{m.locked ? 'opacity-60' : ''}"
						>
							<Icon size={18} strokeWidth={1.75} class="shrink-0" aria-hidden="true" />
							<span class="truncate {hideLabel}">{m.label}</span>
							{#if m.locked}
								<span class="ml-auto flex shrink-0 items-center gap-1 {hideLabel}">
									<span
										class="rounded-md border border-line px-1.5 py-px text-[10px] font-semibold tracking-[0.04em] uppercase"
									>
										{m.tier}
									</span>
									<Lock size={13} strokeWidth={2} aria-hidden="true" />
									<span class="sr-only">terkunci</span>
								</span>
							{/if}
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>
		{/each}
	</nav>

	{#if upgrade}
		<div class="px-3 pb-3 {collapsed ? 'md:hidden' : ''}">
			<div class="rounded-[14px] border border-primary/40 bg-primary/10 p-3.5">
				<div class="flex items-center gap-2">
					<span
						class="grid size-7 shrink-0 place-items-center rounded-[9px] bg-primary text-on-primary"
						aria-hidden="true"
					>
						<Sparkles size={15} strokeWidth={2} />
					</span>
					<p class="min-w-0 text-[13px] leading-tight font-semibold">{upgrade.title}</p>
				</div>
				<p class="mt-2 text-[12px] leading-snug text-muted">
					{#if upgrade.current}Paket Anda: {upgrade.current}.
					{/if}{upgrade.body}
				</p>
				<a
					href={resolve('/app/upgrade')}
					onclick={onCloseMobile}
					class="nd-btn nd-btn-primary mt-3 h-8 min-h-8 w-full text-[12.5px]"
				>
					{upgrade.cta}
				</a>
			</div>
		</div>
		{#if collapsed}
			<div class="flex justify-center pb-2 max-md:hidden">
				<a
					href={resolve('/app/upgrade')}
					class="nd-btn nd-btn-primary size-10 px-0"
					title={upgrade.title}
					aria-label={upgrade.title}
				>
					<Sparkles size={18} strokeWidth={1.75} aria-hidden="true" />
				</a>
			</div>
		{/if}
	{/if}

	<div class="space-y-2 border-t border-line p-3">
		<button
			type="button"
			class="nd-btn nd-btn-quiet h-9 w-full px-3 font-medium max-md:hidden {collapsed
				? 'justify-center px-0'
				: 'justify-start'}"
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
