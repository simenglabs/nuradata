<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
	import Menu from '@lucide/svelte/icons/menu';
	import Moon from '@lucide/svelte/icons/moon';
	import Sun from '@lucide/svelte/icons/sun';
	import SunMoon from '@lucide/svelte/icons/sun-moon';
	import X from '@lucide/svelte/icons/x';
	import Button from '../glass/Button.svelte';
	import Logo from '../ui/Logo.svelte';
	import type { Theme } from '#lib/prefs.js';

	let { theme, onTheme }: { theme: Theme; onTheme: (theme: Theme) => void } = $props();

	const home = resolve('/');
	const links = [
		{ href: `${home}#platform`, label: 'Platform' },
		{ href: `${home}#mengapa`, label: 'Telusuri sumber' },
		{ href: `${home}#cara-kerja`, label: 'Cara kerja' },
		{ href: `${home}#harga`, label: 'Harga' },
		{ href: resolve('/design-system'), label: 'Design system' }
	];
	const account = $derived(
		page.data.user
			? { href: resolve('/app'), label: 'Dashboard' }
			: { href: resolve('/login'), label: 'Masuk' }
	);
	const themes = {
		system: { icon: SunMoon, current: 'Sistem', nextLabel: 'Terang', next: 'light' },
		light: { icon: Sun, current: 'Terang', nextLabel: 'Gelap', next: 'dark' },
		dark: { icon: Moon, current: 'Gelap', nextLabel: 'Sistem', next: 'system' }
	} as const;
	const themeButton = $derived(themes[theme]);
	let open = $state(false);
	let menuToggle: HTMLButtonElement;

	function onKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && open) {
			open = false;
			menuToggle.focus();
		}
	}
</script>

<svelte:window onkeydown={onKeydown} />

<header class="landing-header sticky top-0 z-50">
	<nav class="mx-auto w-full max-w-[1304px] px-4 py-3 sm:px-6 lg:px-8" aria-label="Utama">
		<div class="flex min-h-9 items-center justify-between gap-3">
			<a href={home} aria-label="Nuradata 360 — beranda" class="shrink-0 rounded-[11px]">
				<Logo tone="workspace" />
			</a>

			<ul class="hidden items-center gap-0.5 lg:flex">
				{#each links as link (link.href)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- href sudah di-resolve di script -->
						<a
							href={link.href}
							class="block rounded-[10px] px-3 py-2 text-[13px] font-medium text-muted hover:bg-raised hover:text-fg"
						>
							{link.label}
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>

			<div class="flex shrink-0 items-center gap-1.5">
				<Button
					variant="ghost"
					size="icon"
					type="button"
					icon={themeButton.icon}
					aria-label="Tema: {themeButton.current}. Ganti ke {themeButton.nextLabel}"
					title="Ganti ke tema {themeButton.nextLabel}"
					onclick={() => onTheme(themeButton.next)}
				/>
				<div class="hidden items-center gap-1.5 lg:flex">
					<Button variant="ghost" href={account.href}>{account.label}</Button>
					<Button variant="primary" href="{home}#tantangan" iconRight={ArrowUpRight}>
						Minta demo
					</Button>
				</div>
				<button
					bind:this={menuToggle}
					type="button"
					class="grid size-9 place-items-center rounded-[12px] text-fg hover:bg-raised lg:hidden"
					aria-label={open ? 'Tutup menu' : 'Buka menu'}
					aria-expanded={open}
					aria-controls="landing-menu"
					onclick={() => (open = !open)}
				>
					{#if open}<X size={20} aria-hidden="true" />{:else}<Menu
							size={20}
							aria-hidden="true"
						/>{/if}
				</button>
			</div>
		</div>

		<div id="landing-menu" class="border-t border-line pt-3 lg:hidden {!open ? 'hidden' : 'mt-2'}">
			<ul class="grid gap-0.5">
				{#each links as link (link.href)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- href sudah di-resolve di script -->
						<a
							href={link.href}
							class="block rounded-[10px] px-3 py-2.5 font-medium text-muted hover:bg-raised hover:text-fg"
							onclick={() => (open = false)}
						>
							{link.label}
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>
			<div class="flex gap-2 px-1 pt-2">
				<Button href={account.href} onclick={() => (open = false)}>{account.label}</Button>
				<Button variant="primary" href="{home}#tantangan" onclick={() => (open = false)}>
					Minta demo
				</Button>
			</div>
		</div>
	</nav>
</header>

<style>
	.landing-header {
		color-scheme: dark;
		background: #0e1426;
		border-bottom: 1px solid #a8baff31;
		color: #f5f7ff;
	}
</style>
