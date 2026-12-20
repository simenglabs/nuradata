<script lang="ts">
	import { fmtValue, fullLabel, seriesColor } from '../format.js';
	import type { ChartBlock } from '../types.js';

	/** Batang horizontal (HTML): peringkat berlabel panjang; berkelompok atau bertumpuk. */
	let { block, stacked = false }: { block: ChartBlock; stacked?: boolean } = $props();

	const keys = $derived(block.series[0]?.points.map((p) => String(p[0])) ?? []);
	const value = (si: number, ci: number) => {
		const v = block.series[si]?.points[ci]?.[1];
		return typeof v === 'number' ? v : null;
	};
	const totals = $derived(
		keys.map((_, ci) => block.series.reduce((a, _s, si) => a + Math.max(0, value(si, ci) ?? 0), 0))
	);
	const max = $derived(
		Math.max(
			1e-9,
			...(stacked
				? totals
				: block.series.flatMap((_, si) => keys.map((_k, ci) => Math.abs(value(si, ci) ?? 0))))
		)
	);
	const pct = (v: number) => `${Math.max(v ? 1 : 0, (Math.abs(v) / max) * 100)}%`;
	/** Nilai bertanda (mis. net sentimen): batang divergen dari garis nol di tengah. */
	const diverging = $derived(
		!stacked && block.series.some((_, si) => keys.some((_k, ci) => (value(si, ci) ?? 0) < 0))
	);
	const half = (v: number) => `${(Math.abs(v) / max) * 100}%`;
	/** Seri sentimen bersih: kutub positif/negatif memakai warna semantik sentimen. */
	const poleColor = (key: string | undefined, si: number, v: number) =>
		v < 0 ? 'var(--nd-neg)' : key === 'net' ? 'var(--nd-pos)' : seriesColor(key, si);
	const tip = (ci: number) =>
		block.series.map((s, si) => `${s.name}: ${fmtValue(value(si, ci), block.format)}`).join(' · ');
</script>

<ul class="space-y-2" aria-hidden="true">
	{#each keys as k, ci (ci)}
		<li
			class="group grid grid-cols-[minmax(0,10rem)_1fr_auto] items-center gap-3 text-[12.5px]"
			title="{fullLabel(k)} — {tip(ci)}"
		>
			<span class="truncate group-hover:text-fg">{fullLabel(k)}</span>
			{#if stacked}
				<span
					class="flex h-3 gap-0.5 overflow-hidden rounded-full"
					style="width: {pct(totals[ci])}"
				>
					{#each block.series as s, si (si)}
						{@const v = Math.max(0, value(si, ci) ?? 0)}
						{#if v > 0}
							<span
								class="nd-wipe h-full first:rounded-l-full last:rounded-r-full"
								style="flex: {v} 1 0; background: {seriesColor(s.key, si)}"
							></span>
						{/if}
					{/each}
				</span>
				<span class="text-right font-medium tabular-nums">
					{fmtValue(totals[ci], block.format)}
				</span>
			{:else}
				<span class="space-y-0.5">
					{#each block.series as s, si (si)}
						{@const v = value(si, ci) ?? 0}
						{#if diverging}
							<!-- dua paruh: negatif tumbuh ke kiri, positif ke kanan dari garis nol -->
							<span class="grid {block.series.length > 1 ? 'h-2' : 'h-2.5'} grid-cols-2">
								<span class="flex justify-end border-r border-muted/60">
									{#if v < 0}
										<span
											class="nd-wipe block h-full rounded-l-full"
											style="width: {half(v)}; background: {poleColor(s.key, si, v)}"
										></span>
									{/if}
								</span>
								<span class="flex">
									{#if v > 0}
										<span
											class="nd-wipe block h-full rounded-r-full"
											style="width: {half(v)}; background: {poleColor(s.key, si, v)}"
										></span>
									{/if}
								</span>
							</span>
						{:else}
							<span
								class="block {block.series.length > 1 ? 'h-2' : 'h-2.5'} rounded-full bg-raised"
							>
								<span
									class="nd-wipe block h-full rounded-full"
									style="width: {pct(v)}; background: {seriesColor(s.key, si)}"
								></span>
							</span>
						{/if}
					{/each}
				</span>
				<span class="text-right font-medium tabular-nums">
					{#each block.series as s, si (si)}
						<span class="block leading-tight" title={s.name}>
							{fmtValue(value(si, ci), block.format)}
						</span>
					{/each}
				</span>
			{/if}
		</li>
	{/each}
</ul>
