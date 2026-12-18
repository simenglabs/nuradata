<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Logo from '../ui/Logo.svelte';
	import Button from '../ui/Button.svelte';

	const home = resolve('/');
	const links = $derived([
		{ href: `${home}#platform`, label: 'Platform' },
		{ href: `${home}#cara-kerja`, label: 'Cara kerja' },
		{ href: `${home}#mengapa`, label: 'Mengapa Nuradata' },
		{ href: resolve('/design-system'), label: 'Design system' },
		page.data.user
			? { href: resolve('/app'), label: 'Dashboard' }
			: { href: resolve('/login'), label: 'Masuk' }
	]);
	let open = $state(false);
</script>

<header class="section-x fixed inset-x-0 top-0 z-50 bg-ink-900/95 backdrop-blur">
	<nav class="container-site flex items-center justify-between py-3" aria-label="Utama">
		<a href={home} aria-label="Nuradata 360 — beranda"><Logo /></a>

		<div class="hidden items-center gap-10 lg:flex">
			<ul class="flex items-center gap-[30px]">
				{#each links as l (l.href)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- href sudah di-resolve() di <script> -->
						<a
							href={l.href}
							class="font-label text-base leading-[1.2] text-alabaster-200 uppercase transition-colors hover:text-lemon-300"
						>
							{l.label}
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>
			<Button variant="nav" href="{home}#tantangan">Minta demo</Button>
		</div>

		<button
			class="text-alabaster-200 lg:hidden"
			aria-label={open ? 'Tutup menu' : 'Buka menu'}
			aria-expanded={open}
			onclick={() => (open = !open)}
		>
			<svg viewBox="0 0 24 24" class="size-7" fill="none" stroke="currentColor" stroke-width="1.5">
				{#if open}<path d="M6 6l12 12M18 6 6 18" />{:else}<path d="M3 7h18M3 12h18M3 17h18" />{/if}
			</svg>
		</button>
	</nav>

	{#if open}
		<div class="container-site rule-forest border-t pb-6 lg:hidden">
			<ul class="flex flex-col py-2">
				{#each links as l (l.href)}
					<li>
						<!-- eslint-disable svelte/no-navigation-without-resolve -- href sudah di-resolve() di <script> -->
						<a
							href={l.href}
							onclick={() => (open = false)}
							class="block py-3 font-label text-lg text-alabaster-200 uppercase"
						>
							{l.label}
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</li>
				{/each}
			</ul>
			<Button variant="nav" href="{home}#tantangan" onclick={() => (open = false)}>
				Minta demo
			</Button>
		</div>
	{/if}
</header>
