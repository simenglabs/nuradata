<script lang="ts">
	import type { Snippet } from 'svelte';
	import Calendar from '@lucide/svelte/icons/calendar';
	import { Glass } from '#lib/components/glass/index.js';
	import { periodLabel } from './format.js';

	let {
		title,
		lead,
		days,
		eyebrow,
		actions
	}: {
		title: string;
		lead: string;
		/** Rentang data aktif; tampil sebagai chip periode. */
		days?: number;
		eyebrow?: string;
		actions?: Snippet;
	} = $props();
</script>

<svelte:head><title>{title} — Nuradata 360</title></svelte:head>

<div class="nd-rise flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
	<div class="min-w-0">
		{#if eyebrow}
			<p class="text-[12px] font-semibold tracking-[0.08em] text-muted uppercase">{eyebrow}</p>
		{/if}
		<h1 class="text-[28px] leading-tight font-bold tracking-[-0.025em] sm:text-[34px]">{title}</h1>
		<p class="mt-1 text-[14px] text-muted">{lead}</p>
	</div>
	<div class="flex flex-wrap items-center gap-2">
		{#if days}
			<Glass
				class="inline-flex h-9 items-center gap-2 rounded-full px-3.5 text-[13px] font-medium tabular-nums"
			>
				<Calendar size={15} strokeWidth={1.75} class="text-muted" aria-hidden="true" />
				<span class="sr-only">Periode data:</span>
				{periodLabel(days)}
			</Glass>
		{/if}
		{@render actions?.()}
	</div>
</div>
