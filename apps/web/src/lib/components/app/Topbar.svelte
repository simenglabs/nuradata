<script lang="ts">
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Search from '@lucide/svelte/icons/search';
	import X from '@lucide/svelte/icons/x';
	import Menu from '@lucide/svelte/icons/menu';
	import SunMoon from '@lucide/svelte/icons/sun-moon';
	import Sun from '@lucide/svelte/icons/sun';
	import Moon from '@lucide/svelte/icons/moon';
	import LogOut from '@lucide/svelte/icons/log-out';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import { pbTime } from '#lib/tiers.js';
	import type { SessionUser } from '#lib/server/pocketbase.js';
	import type { Theme } from '#lib/prefs.js';
	import { withParams } from '#lib/components/dashboard/url.svelte.js';
	import { initials } from './nav.js';

	let {
		user,
		tierName = '',
		showUpgrade = false,
		showSearch,
		keyword,
		theme,
		reducedTransparency,
		onTheme,
		onTransparency,
		onOpenMobile
	}: {
		user: SessionUser;
		tierName?: string;
		showUpgrade?: boolean;
		showSearch: boolean;
		keyword: string;
		theme: Theme;
		reducedTransparency: boolean;
		onTheme: (t: Theme) => void;
		onTransparency: (reduced: boolean) => void;
		onOpenMobile: () => void;
	} = $props();

	const THEME_OPTIONS = [
		{ v: 'system', label: 'Ikuti sistem', Icon: SunMoon },
		{ v: 'light', label: 'Terang', Icon: Sun },
		{ v: 'dark', label: 'Gelap', Icon: Moon }
	] as const;
	const searchFilters = ['days', 'sentiment', 'scope', 'source', 'province'];
	const dateFmt = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium' });
	const planUntil = $derived.by(() => {
		const t = pbTime(user.planUntil);
		return Number.isFinite(t) && !user.planExpired ? dateFmt.format(t) : '';
	});

	let searchEl = $state<HTMLInputElement>();
	let menuOpen = $state(false);
	let menuEl = $state<HTMLDetailsElement>();
	// Ditentukan setelah mount agar teks SSR dan hydration sama.
	let isMac = $state(false);
	onMount(() => {
		isMac = /Mac|iPhone|iPad/.test(navigator.platform);
	});

	function onKey(e: KeyboardEvent) {
		// Cmd/Ctrl+K → fokus ke pencarian global
		if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k' && searchEl) {
			e.preventDefault();
			searchEl.focus();
			searchEl.select();
		}
		if (e.key === 'Escape' && menuOpen) {
			menuOpen = false;
			menuEl?.querySelector('summary')?.focus();
		}
	}
	function onPointer(e: PointerEvent) {
		if (menuOpen && menuEl && !menuEl.contains(e.target as Node)) menuOpen = false;
	}
</script>

<svelte:window onkeydown={onKey} onpointerdown={onPointer} />

<header
	class="nd-glass sticky top-3 z-30 flex h-16 items-center gap-2 rounded-[20px] px-3 sm:gap-3"
>
	<button
		type="button"
		class="nd-btn nd-btn-quiet size-10 px-0 md:hidden"
		aria-label="Buka menu"
		aria-controls="app-sidebar"
		onclick={onOpenMobile}
	>
		<Menu size={20} strokeWidth={1.75} />
	</button>

	{#if showSearch}
		<form
			method="get"
			role="search"
			aria-label="Pencarian dashboard"
			data-sveltekit-reset="false"
			class="relative flex min-w-0 flex-1 items-center md:max-w-lg"
		>
			{#each searchFilters as name (name)}
				{@const value = page.url.searchParams.get(name)}
				{#if value}<input type="hidden" {name} {value} />{/if}
			{/each}
			<Search
				size={18}
				strokeWidth={1.75}
				class="pointer-events-none absolute left-3 text-muted"
				aria-hidden="true"
			/>
			<label for="dashboard-keyword" class="sr-only">Cari topik, artikel, atau entitas</label>
			<input
				bind:this={searchEl}
				id="dashboard-keyword"
				type="search"
				name="q"
				value={keyword}
				maxlength="200"
				placeholder="Cari topik, artikel, atau entitas"
				aria-keyshortcuts="Meta+K Control+K"
				class="nd-control h-10 w-full min-w-0 pr-10 pl-10 text-[14px] sm:pr-16 [&::-webkit-search-cancel-button]:hidden"
			/>
			{#if keyword}
				<!-- eslint-disable svelte/no-navigation-without-resolve -- query string pada halaman ini -->
				<a
					href={withParams({ q: null, page: null })}
					class="absolute right-2 grid size-7 place-items-center rounded-lg text-muted hover:bg-raised hover:text-fg"
					aria-label="Hapus kata kunci"
				>
					<X size={16} strokeWidth={1.75} />
				</a>
				<!-- eslint-enable svelte/no-navigation-without-resolve -->
			{:else}
				<kbd
					class="pointer-events-none absolute right-2 hidden rounded-md border border-line bg-raised px-1.5 py-0.5 text-[11px] font-medium text-muted sm:block"
					aria-hidden="true"
				>
					{isMac ? '⌘' : 'Ctrl'} K
				</kbd>
			{/if}
		</form>
	{:else}
		<div class="flex-1"></div>
	{/if}

	<div class="ml-auto flex items-center gap-2">
		{#if showUpgrade}
			<a
				href={resolve('/app/upgrade')}
				class="nd-btn nd-btn-secondary h-10 gap-2 px-3 text-[13px]"
				title={tierName ? `Paket ${tierName}` : undefined}
			>
				<Sparkles size={16} strokeWidth={1.75} aria-hidden="true" />
				<span class="max-sm:sr-only">Upgrade</span>
			</a>
		{/if}
		<div
			role="radiogroup"
			aria-label="Tema tampilan"
			class="hidden items-center rounded-[12px] border border-line bg-raised p-0.5 sm:flex"
		>
			{#each THEME_OPTIONS as o (o.v)}
				<button
					type="button"
					role="radio"
					aria-checked={theme === o.v}
					aria-label={o.label}
					title={o.label}
					onclick={() => onTheme(o.v)}
					class="grid size-8 place-items-center rounded-[10px] transition-colors duration-150 {theme ===
					o.v
						? 'bg-surface text-primary shadow-sm'
						: 'text-muted hover:text-fg'}"
				>
					<o.Icon size={16} strokeWidth={1.75} aria-hidden="true" />
				</button>
			{/each}
		</div>

		<details class="relative" bind:this={menuEl} bind:open={menuOpen}>
			<summary
				class="grid size-10 cursor-pointer list-none place-items-center rounded-[12px] border border-line bg-raised text-[12px] font-bold transition-colors hover:border-control [&::-webkit-details-marker]:hidden"
				aria-label="Menu profil"
			>
				{initials(user.name, user.email)}
			</summary>
			<div
				class="nd-panel absolute top-12 right-0 z-50 w-72 max-w-[calc(100dvw-3rem)] p-2"
				role="group"
				aria-label="Profil dan preferensi"
			>
				<div class="px-3 py-2">
					<p class="truncate text-[14px] font-semibold">{user.name || user.email}</p>
					<p class="truncate text-[12px] text-muted">{user.email}</p>
					{#if tierName}
						<p class="mt-1 text-[12px] text-muted">
							Paket: {tierName}{planUntil ? ` · sampai ${planUntil}` : ''}
						</p>
					{:else}
						<p class="mt-1 text-[12px] text-muted">Role: {user.roleName}</p>
					{/if}
				</div>
				<div class="my-1 border-t border-line"></div>
				<fieldset class="px-3 py-2 sm:hidden">
					<legend class="nd-label mb-2">Tema</legend>
					<div class="grid grid-cols-3 gap-1">
						{#each THEME_OPTIONS as o (o.v)}
							<button
								type="button"
								aria-pressed={theme === o.v}
								onclick={() => onTheme(o.v)}
								class="nd-btn nd-btn-secondary min-h-9 px-2 text-[12px] {theme === o.v
									? 'border-primary text-primary'
									: ''}"
							>
								{o.label.replace('Ikuti ', '')}
							</button>
						{/each}
					</div>
				</fieldset>
				<label
					class="flex cursor-pointer items-center justify-between gap-3 rounded-[10px] px-3 py-2.5 text-[13px] hover:bg-raised"
				>
					<span>
						Kurangi transparansi
						<span class="block text-[12px] text-muted">Panel kaca jadi solid</span>
					</span>
					<input
						type="checkbox"
						class="size-4 accent-[var(--nd-primary)]"
						checked={reducedTransparency}
						onchange={(e) => onTransparency(e.currentTarget.checked)}
					/>
				</label>
				<div class="my-1 border-t border-line"></div>
				<form method="post" action={resolve('/logout')}>
					<button
						type="submit"
						class="flex w-full items-center gap-2.5 rounded-[10px] px-3 py-2.5 text-[13px] text-fg hover:bg-raised"
					>
						<LogOut size={16} strokeWidth={1.75} aria-hidden="true" /> Keluar
					</button>
				</form>
			</div>
		</details>
	</div>
</header>
