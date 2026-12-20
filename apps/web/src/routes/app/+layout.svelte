<script lang="ts">
	import { navigating } from '$app/state';
	import Sidebar from '#lib/components/app/Sidebar.svelte';
	import Topbar from '#lib/components/app/Topbar.svelte';
	import { PREF_COOKIES, savePref, type Theme } from '#lib/prefs.js';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
	const keywordQuery = $derived(data.keyword ? `?q=${encodeURIComponent(data.keyword)}` : '');

	// Nilai awal dari cookie (SSR); bisa diubah pengguna tanpa memuat ulang data.
	let theme = $derived<Theme>(data.prefs.theme);
	let reduced = $derived(data.prefs.reducedTransparency);
	let collapsed = $derived(data.prefs.sidebarCollapsed);
	let mobileOpen = $state(false);

	// Pasang tema di <html>: juga saat masuk /app lewat navigasi klien dari halaman publik.
	$effect(() => {
		const root = document.documentElement;
		root.dataset.theme = theme;
		root.dataset.transparency = reduced ? 'reduced' : '';
		return () => {
			root.dataset.theme = '';
			root.dataset.transparency = '';
		};
	});

	function setTheme(t: Theme) {
		theme = t;
		savePref(PREF_COOKIES.theme, t);
	}
	function setTransparency(r: boolean) {
		reduced = r;
		savePref(PREF_COOKIES.transparency, r ? 'reduced' : 'normal');
	}
	function toggleCollapse() {
		collapsed = !collapsed;
		savePref(PREF_COOKIES.sidebar, collapsed ? 'collapsed' : 'expanded');
	}
	const busy = $derived(!!navigating.to);
</script>

<div class="nd-app min-h-dvh">
	<a
		href="#konten"
		class="sr-only z-[70] rounded-lg bg-primary px-3 py-2 text-on-primary focus:not-sr-only focus:fixed focus:top-4 focus:left-4"
	>
		Lewati ke konten
	</a>

	{#if busy}
		<div
			class="fixed inset-x-0 top-0 z-[70] h-0.5 overflow-hidden"
			role="status"
			aria-label="Memuat"
		>
			<div class="nd-progress h-full w-1/3 bg-primary"></div>
		</div>
	{/if}

	<Sidebar
		user={data.user}
		lockedMenus={data.lockedMenus}
		{keywordQuery}
		{collapsed}
		{mobileOpen}
		onToggleCollapse={toggleCollapse}
		onCloseMobile={() => (mobileOpen = false)}
	/>

	<div
		class="flex min-h-dvh flex-col px-3 transition-[padding] duration-200 ease-out sm:pr-4 {collapsed
			? 'md:pl-[96px]'
			: 'md:pl-[264px]'}"
	>
		<Topbar
			user={data.user}
			tierName={data.tierName}
			showUpgrade={data.showUpgrade}
			showSearch={data.showSearch}
			keyword={data.keyword}
			{theme}
			reducedTransparency={reduced}
			onTheme={setTheme}
			onTransparency={setTransparency}
			onOpenMobile={() => (mobileOpen = true)}
		/>
		<main
			id="konten"
			tabindex="-1"
			aria-busy={busy}
			class="mx-auto w-full max-w-[1600px] min-w-0 flex-1 pt-6 pb-10 outline-none sm:px-1"
		>
			{@render children()}
		</main>
	</div>
</div>

<style>
	.nd-progress {
		animation: nd-progress 1.1s cubic-bezier(0.2, 0.8, 0.2, 1) infinite;
	}
	@keyframes nd-progress {
		from {
			transform: translateX(-100%);
		}
		to {
			transform: translateX(300%);
		}
	}
</style>
