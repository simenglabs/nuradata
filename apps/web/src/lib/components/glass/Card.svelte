<script lang="ts">
	import type { Snippet } from 'svelte';
	import Glass from './Glass.svelte';

	let {
		title,
		sub,
		id,
		i = 0,
		class: klass = '',
		action,
		children
	}: {
		title: string;
		sub?: string;
		id?: string;
		/** Urutan untuk animasi masuk bertahap */
		i?: number;
		class?: string;
		action?: Snippet;
		children: Snippet;
	} = $props();
	const uid = $props.id();
</script>

<!-- Panel data: kaca tebal (cukup opak untuk keterbacaan angka) -->
<Glass
	as="section"
	material="thick"
	class="nd-rise min-w-0 rounded-[22px] p-5 {klass}"
	style="--i:{i}"
	{id}
	aria-labelledby="{uid}-t"
>
	<div class="mb-4 flex items-start justify-between gap-3">
		<div class="min-w-0">
			<h2 id="{uid}-t" class="text-[16px] font-semibold tracking-[-0.005em]">{title}</h2>
			{#if sub}<p class="mt-0.5 text-[12.5px] text-muted">{sub}</p>{/if}
		</div>
		{@render action?.()}
	</div>
	{@render children()}
</Glass>
