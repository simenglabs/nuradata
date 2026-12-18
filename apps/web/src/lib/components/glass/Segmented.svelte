<script lang="ts">
	import type { Component } from 'svelte';

	type Item = { value: string; label: string; href?: string; icon?: Component };
	let {
		items,
		value,
		label,
		onselect,
		tone = 'neutral',
		iconOnly = false,
		class: klass = ''
	}: {
		items: Item[];
		value: string;
		/** Nama grup untuk pembaca layar */
		label: string;
		/** Mode tombol (radio). Tanpa ini, item ber-href menjadi tautan. */
		onselect?: (v: string) => void;
		tone?: 'neutral' | 'primary';
		iconOnly?: boolean;
		class?: string;
	} = $props();

	let root = $state<HTMLElement>();
	let els = $state<HTMLElement[]>([]);
	let ind = $state<{ x: number; w: number } | null>(null);
	let animate = $state(false);

	// Indikator meluncur ke item aktif. Sebelum terukur (SSR), item aktif memakai latarnya sendiri.
	function measure() {
		const i = items.findIndex((it) => it.value === value);
		const el = els[i];
		ind = el ? { x: el.offsetLeft, w: el.offsetWidth } : null;
	}
	$effect(() => {
		void value;
		void items.length;
		measure();
	});
	$effect(() => {
		if (!root) return;
		const ro = new ResizeObserver(measure);
		ro.observe(root);
		const id = requestAnimationFrame(() => (animate = true));
		return () => {
			ro.disconnect();
			cancelAnimationFrame(id);
		};
	});

	const activeText = $derived(tone === 'primary' ? 'text-on-primary' : 'text-fg');
	const item = $derived(
		`relative z-10 inline-flex h-8 items-center justify-center gap-1.5 rounded-[10px] text-[13px] font-medium
		transition-colors duration-200 ${iconOnly ? 'w-8' : 'px-3'}`
	);
</script>

<div
	bind:this={root}
	class="relative inline-flex items-center rounded-[13px] border border-line bg-raised p-[3px] shadow-[inset_0_1px_2px_var(--g-shadow-1)] {klass}"
	role={onselect ? 'radiogroup' : 'group'}
	aria-label={label}
>
	{#if ind}
		<span
			aria-hidden="true"
			class="absolute top-[3px] bottom-[3px] left-0 rounded-[10px] {tone === 'primary'
				? 'btn-primary shadow-[inset_0_1px_0_rgb(255_255_255/0.35),0_4px_12px_-4px_var(--nd-primary)]'
				: 'bg-surface shadow-[0_1px_2px_var(--g-shadow-1),0_2px_8px_-2px_var(--g-shadow-2),inset_0_1px_0_var(--g-edge)]'}"
			style="width:{ind.w}px;transform:translateX({ind.x}px);{animate
				? 'transition:transform 420ms var(--nd-spring),width 420ms var(--nd-spring)'
				: ''}"
		></span>
	{/if}
	{#each items as it, i (it.value)}
		{@const on = it.value === value}
		{@const pre =
			on && !ind
				? tone === 'primary'
					? 'btn-primary text-on-primary'
					: 'bg-surface text-fg shadow-sm'
				: ''}
		{#if onselect}
			<button
				bind:this={els[i]}
				type="button"
				role="radio"
				aria-checked={on}
				aria-label={iconOnly ? it.label : undefined}
				title={iconOnly ? it.label : undefined}
				class="{item} {on ? activeText : 'text-muted hover:text-fg'} {pre}"
				onclick={() => onselect(it.value)}
			>
				{#if it.icon}<it.icon size={16} strokeWidth={1.75} aria-hidden="true" />{/if}
				{#if !iconOnly}{it.label}{/if}
			</button>
		{:else}
			<!-- eslint-disable svelte/no-navigation-without-resolve -- href dibangun pemanggil (query string) -->
			<a
				bind:this={els[i]}
				href={it.href}
				aria-current={on ? 'true' : undefined}
				aria-label={iconOnly ? it.label : undefined}
				class="{item} {on ? activeText : 'text-muted hover:text-fg'} {pre}"
			>
				{#if it.icon}<it.icon size={16} strokeWidth={1.75} aria-hidden="true" />{/if}
				{#if !iconOnly}{it.label}{/if}
			</a>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		{/if}
	{/each}
</div>
