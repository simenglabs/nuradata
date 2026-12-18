<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLAttributes } from 'svelte/elements';
	import { sheen as sheenFx } from './motion.js';

	let {
		as = 'div',
		material = 'regular',
		sheen = false,
		class: klass = '',
		children,
		...rest
	}: {
		/** Elemen HTML yang dirender */
		as?: string;
		/** regular: navigasi & kontrol · thick: panel data (lebih opak, tetap terbaca) */
		material?: 'regular' | 'thick';
		/** Kilau mengikuti pointer */
		sheen?: boolean;
		class?: string;
		children?: Snippet;
	} & HTMLAttributes<HTMLElement> = $props();
</script>

<svelte:element
	this={as}
	class="{material === 'thick' ? 'nd-glass-thick' : 'nd-glass'} {sheen ? 'nd-sheen' : ''} {klass}"
	{@attach sheen && sheenFx}
	{...rest}
>
	{@render children?.()}
</svelte:element>
