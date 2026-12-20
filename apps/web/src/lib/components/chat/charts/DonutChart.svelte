<script lang="ts">
	import { fmtValue, fullLabel, seriesColor } from '../format.js';
	import type { ChartBlock } from '../types.js';

	/** Proporsi satu ukuran (≤8 kategori). Kategori sentimen memakai warna semantiknya. */
	let { block }: { block: ChartBlock } = $props();

	const SENT: Record<string, string> = { positif: 'pos', netral: 'neu', negatif: 'neg' };
	const items = $derived(
		(block.series[0]?.points ?? [])
			.map((p, i) => ({
				label: String(p[0]),
				v: typeof p[1] === 'number' ? Math.max(0, p[1]) : 0,
				color: seriesColor(SENT[String(p[0]).toLowerCase()], i)
			}))
			.filter((it) => it.v > 0)
	);
	const total = $derived(items.reduce((a, b) => a + b.v, 0));
	const R = 70;
	const r = 46;
	/** Busur dengan celah kecil antar segmen. */
	const arcs = $derived.by(() => {
		let a0 = -Math.PI / 2;
		const gap = items.length > 1 ? 0.025 : 0;
		return items.map((it) => {
			const sweep = (it.v / (total || 1)) * Math.PI * 2;
			const s = a0 + gap / 2;
			const e = a0 + sweep - gap / 2;
			a0 += sweep;
			const large = e - s > Math.PI ? 1 : 0;
			const p = (rad: number, ang: number) =>
				`${80 + rad * Math.cos(ang)} ${80 + rad * Math.sin(ang)}`;
			const d =
				sweep >= Math.PI * 2 - 1e-6
					? `M${p(R, 0)} A${R} ${R} 0 1 1 ${p(R, Math.PI)} A${R} ${R} 0 1 1 ${p(R, 0)} M${p(r, 0)} A${r} ${r} 0 1 0 ${p(r, Math.PI)} A${r} ${r} 0 1 0 ${p(r, 0)} Z`
					: `M${p(R, s)} A${R} ${R} 0 ${large} 1 ${p(R, e)} L${p(r, e)} A${r} ${r} 0 ${large} 0 ${p(r, s)} Z`;
			return { ...it, d };
		});
	});
	let hover = $state<number | null>(null);
	const share = (v: number) =>
		`${new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 }).format((v / (total || 1)) * 100)}%`;
</script>

<div class="flex flex-wrap items-center gap-6">
	<svg viewBox="0 0 160 160" class="size-40 shrink-0" aria-hidden="true">
		<g class="nd-wipe">
			{#each arcs as a, i (i)}
				<path
					d={a.d}
					style="fill: {a.color}"
					fill-rule="evenodd"
					opacity={hover === null || hover === i ? 1 : 0.4}
					role="presentation"
					onpointerenter={() => (hover = i)}
					onpointerleave={() => (hover = null)}
				/>
			{/each}
		</g>
		<text x="80" y="76" text-anchor="middle" class="fill-muted text-[11px]">
			{hover === null ? 'Total' : arcs[hover]?.label}
		</text>
		<text x="80" y="94" text-anchor="middle" class="fill-fg text-[15px] font-semibold tabular-nums">
			{hover === null ? fmtValue(total, block.format) : share(arcs[hover]?.v ?? 0)}
		</text>
	</svg>
	<ul class="min-w-40 flex-1 space-y-1.5 text-[12.5px]">
		{#each arcs as a, i (i)}
			<li
				class="flex items-center gap-2"
				onpointerenter={() => (hover = i)}
				onpointerleave={() => (hover = null)}
			>
				<span class="size-2.5 shrink-0 rounded-full" style="background: {a.color}"></span>
				<span class="min-w-0 flex-1 truncate">{fullLabel(a.label)}</span>
				<span class="text-muted tabular-nums">{share(a.v)}</span>
				<span class="w-20 text-right font-medium tabular-nums">{fmtValue(a.v, block.format)}</span>
			</li>
		{/each}
	</ul>
</div>
