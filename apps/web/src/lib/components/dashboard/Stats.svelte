<script lang="ts">
	import type { Component } from 'svelte';
	import { Stat } from '#lib/components/glass/index.js';
	import { fmtInt, fmtPct } from './format.js';

	type Kpi = {
		/** Nama metrik */
		k: string;
		/** Nilai numerik; null = tidak tersedia */
		n: number | null;
		/** int: bilangan bulat · pct: persen 0–100 */
		fmt?: 'int' | 'pct';
		/** Konteks: denominator, unit, atau penjelasan */
		sub?: string;
		icon?: Component;
	};
	let { items }: { items: Kpi[] } = $props();
</script>

<dl class="grid grid-cols-2 gap-3 {items.length > 3 ? 'xl:grid-cols-4' : 'xl:grid-cols-3'}">
	{#each items as t, i (t.k)}
		<Stat
			label={t.k}
			value={t.n}
			format={t.fmt === 'pct' ? fmtPct : fmtInt}
			sub={t.sub}
			icon={t.icon}
			i={i + 1}
		/>
	{/each}
</dl>
