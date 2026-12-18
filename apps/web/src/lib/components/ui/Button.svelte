<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';
	import Chevron from './Chevron.svelte';

	type Variant = 'light' | 'dark' | 'ghost' | 'ghost-light' | 'link' | 'link-light' | 'nav';
	type Props = {
		variant?: Variant;
		href?: string;
		chevron?: boolean;
		class?: string;
		children: Snippet;
	} & Omit<HTMLAnchorAttributes & HTMLButtonAttributes, 'class' | 'children'>;

	let {
		variant = 'dark',
		href,
		chevron = true,
		class: klass = '',
		children,
		...rest
	}: Props = $props();

	const base =
		'group inline-flex items-center gap-3 font-label font-semibold uppercase tracking-[0.04em] text-base leading-[1.3] whitespace-nowrap transition-[color,background-color,border-color,box-shadow] duration-200 disabled:opacity-50 disabled:pointer-events-none';
	const variants: Record<Variant, string> = {
		// Tombol putih di atas latar gelap (hero)
		light:
			'rounded-sm border border-white bg-white text-ink-900 py-3 pr-3.5 pl-7 hover:shadow-[0_0_0_4px_rgb(255_255_255/0.18)]',
		// Tombol charcoal di atas latar terang
		dark: 'rounded-sm border border-ink-900 bg-ink-900 text-white py-3 pr-3.5 pl-7 hover:bg-ink-700 hover:border-ink-700',
		ghost:
			'rounded-sm border border-ink-900 text-ink-900 py-3 pr-3.5 pl-7 hover:bg-ink-900 hover:text-white',
		'ghost-light':
			'rounded-sm border border-alabaster-200 text-alabaster-200 py-3 pr-3.5 pl-7 hover:bg-alabaster-200 hover:text-ink-900',
		link: 'text-forest-600 py-3 pr-3.5 pl-0 hover:text-ink-900',
		'link-light': 'text-alabaster-200 py-3 pr-3.5 pl-0 hover:text-lemon-300',
		// Tombol ghost kecil di navbar
		nav: 'rounded-xs border border-alabaster-200 text-alabaster-200 px-5 py-3 hover:bg-lemon-300 hover:border-lemon-300 hover:text-ink-900'
	};
	const cls = $derived(`${base} ${variants[variant]} ${klass}`);
</script>

{#if href}
	<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href di-resolve oleh pemanggil -->
	<a {href} class={cls} {...rest as HTMLAnchorAttributes}>
		{@render children()}
		{#if chevron && variant !== 'nav'}<Chevron />{/if}
	</a>
{:else}
	<button class={cls} {...rest as HTMLButtonAttributes}>
		{@render children()}
		{#if chevron && variant !== 'nav'}<Chevron />{/if}
	</button>
{/if}
