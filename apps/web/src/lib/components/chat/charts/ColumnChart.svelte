<script lang="ts">
	import { axisLabel, fmtTick, fmtValue, fullLabel, niceMax, seriesColor } from '../format.js';
	import type { ChartBlock } from '../types.js';

	/** Batang vertikal: berkelompok (bar) atau bertumpuk (stacked_bar). Cocok untuk tanggal
	 *  atau sedikit kategori berlabel pendek. */
	let { block, stacked = false }: { block: ChartBlock; stacked?: boolean } = $props();

	const keys = $derived(block.series[0]?.points.map((p) => String(p[0])) ?? []);
	const value = (si: number, ci: number) => {
		const v = block.series[si]?.points[ci]?.[1];
		return typeof v === 'number' ? v : 0;
	};
	const totals = $derived(
		keys.map((_, ci) => block.series.reduce((a, _s, si) => a + Math.max(0, value(si, ci)), 0))
	);
	const all = $derived(block.series.flatMap((_, si) => keys.map((_k, ci) => value(si, ci))));
	const lo = $derived(stacked ? 0 : Math.min(0, ...all));
	const hi = $derived(niceMax(stacked ? Math.max(...totals) : Math.max(...all, 0)));

	let cw = $state(600);
	const W = $derived(Math.max(260, Math.round(cw)));
	const H = 230;
	const PAD = { t: 12, r: 8, b: 28, l: 54 };
	const iw = $derived(W - PAD.l - PAD.r);
	const ih = H - PAD.t - PAD.b;
	const band = $derived(iw / Math.max(1, keys.length));
	const groupW = $derived(Math.min(56, band * 0.72));
	const n = $derived(block.series.length);
	const barW = $derived(stacked ? groupW : Math.max(2, (groupW - (n - 1) * 2) / n));
	const y = (v: number) => PAD.t + ih - ((v - lo) / (hi - lo || 1)) * ih;
	const ticks = $derived(lo < 0 ? [lo, 0, hi] : [0, hi / 2, hi]);
	/** Label sumbu X: tampilkan sebagian bila terlalu rapat. */
	const step = $derived(Math.max(1, Math.ceil(keys.length / Math.max(1, Math.floor(iw / 64)))));

	/** `top`: segmen teratas tumpukan / batang tunggal → hanya ujung data yang dibulatkan. */
	type Bar = { si: number; ci: number; x: number; y: number; h: number; v: number; top: boolean };
	const bars = $derived.by<Bar[]>(() => {
		const out: Bar[] = [];
		keys.forEach((_, ci) => {
			const gx = PAD.l + band * ci + (band - groupW) / 2;
			let acc = 0;
			block.series.forEach((_s, si) => {
				const v = value(si, ci);
				if (stacked) {
					const v0 = Math.max(0, v);
					const top = y(acc + v0);
					// celah 2px antar segmen (warna permukaan)
					const h = Math.max(0, y(acc) - top - (acc > 0 ? 2 : 0));
					out.push({ si, ci, x: gx, y: top, h, v, top: false });
					acc += v0;
				} else {
					const top = y(Math.max(0, v));
					out.push({
						si,
						ci,
						x: gx + si * (barW + 2),
						y: top,
						h: Math.abs(y(v) - y(0)),
						v,
						top: true
					});
				}
			});
		});
		if (stacked) {
			// segmen teratas yang terlihat pada tiap kategori
			for (let ci = 0; ci < keys.length; ci++) {
				const seg = out.filter((b) => b.ci === ci && b.h > 0).at(-1);
				if (seg) seg.top = true;
			}
		}
		return out;
	});
	let hover = $state<number | null>(null);
</script>

<div class="relative" bind:clientWidth={cw}>
	<svg
		viewBox="0 0 {W} {H}"
		class="block h-auto w-full"
		aria-hidden="true"
		onpointerleave={() => (hover = null)}
	>
		{#each ticks as t, i (i)}
			<line
				x1={PAD.l}
				x2={W - PAD.r}
				y1={y(t)}
				y2={y(t)}
				class="stroke-grid"
				stroke-dasharray={t === 0 ? undefined : '2 4'}
			/>
			<text
				x={PAD.l - 6}
				y={y(t) + 4}
				text-anchor="end"
				class="fill-muted text-[11px] tabular-nums"
			>
				{fmtTick(t, block.format)}
			</text>
		{/each}
		{#each keys as k, ci (ci)}
			{#if ci % step === 0}
				<text
					x={PAD.l + band * ci + band / 2}
					y={H - 8}
					text-anchor="middle"
					class="fill-muted text-[11px]"
				>
					{axisLabel(k, 10)}
				</text>
			{/if}
			<!-- area sentuh selebar pita kategori -->
			<rect
				x={PAD.l + band * ci}
				y={PAD.t}
				width={band}
				height={ih}
				fill="transparent"
				role="presentation"
				onpointerenter={() => (hover = ci)}
			/>
		{/each}
		<g class="nd-wipe pointer-events-none">
			{#each bars as b (`${b.si}-${b.ci}`)}
				<rect
					x={b.x}
					y={b.y}
					width={barW}
					height={b.h}
					rx={b.top ? Math.min(4, barW / 2) : 0}
					style="fill: {seriesColor(block.series[b.si].key, b.si)}"
					opacity={hover === null || hover === b.ci ? 1 : 0.45}
				/>
			{/each}
		</g>
	</svg>
	{#if hover !== null}
		<div
			class="nd-glass nd-pop pointer-events-none absolute top-0 z-10 -translate-x-1/2 rounded-[14px] px-3 py-2 text-[12.5px] whitespace-nowrap"
			style="left: {Math.min(85, Math.max(15, ((PAD.l + band * hover + band / 2) / W) * 100))}%"
		>
			<p class="text-muted">{fullLabel(keys[hover])}</p>
			{#each block.series as s, si (si)}
				<p class="flex items-center gap-2 tabular-nums">
					<span class="size-2 rounded-full" style="background: {seriesColor(s.key, si)}"></span>
					{#if n > 1}<span class="text-muted">{s.name}</span>{/if}
					<span class="font-semibold">{fmtValue(value(si, hover), block.format)}</span>
				</p>
			{/each}
			{#if stacked && n > 1}
				<p class="mt-0.5 border-t border-line pt-0.5 tabular-nums">
					Total <span class="font-semibold">{fmtValue(totals[hover], block.format)}</span>
				</p>
			{/if}
		</div>
	{/if}
</div>
