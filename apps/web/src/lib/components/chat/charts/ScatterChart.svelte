<script lang="ts">
	import { fmtTick, fmtValue, SERIES } from '../format.js';
	import type { ChartBlock } from '../types.js';

	/** Hubungan dua ukuran antar item (mis. PER vs ROE), titik diberi label. */
	let { block }: { block: ChartBlock } = $props();

	const pts = $derived(
		(block.series[0]?.points ?? []).flatMap((p) =>
			typeof p[0] === 'number' && typeof p[1] === 'number'
				? [{ x: p[0], y: p[1], label: String(p[2] ?? '') }]
				: []
		)
	);
	const ext = (vs: number[]) => {
		const lo = Math.min(...vs);
		const hi = Math.max(...vs);
		const pad = (hi - lo || Math.abs(hi) || 1) * 0.1;
		return [lo - pad, hi + pad] as const;
	};
	const [x0, x1] = $derived(ext(pts.map((p) => p.x)));
	const [y0, y1] = $derived(ext(pts.map((p) => p.y)));

	let cw = $state(600);
	const W = $derived(Math.max(260, Math.round(cw)));
	const H = 260;
	const PAD = { t: 14, r: 16, b: 38, l: 56 };
	const iw = $derived(W - PAD.l - PAD.r);
	const ih = H - PAD.t - PAD.b;
	const sx = (v: number) => PAD.l + ((v - x0) / (x1 - x0 || 1)) * iw;
	const sy = (v: number) => PAD.t + ih - ((v - y0) / (y1 - y0 || 1)) * ih;
	const xf = $derived(block.x.format);
	const yf = $derived(block.y?.format ?? block.format);
	/** Label langsung hanya bila titik sedikit (hindari tabrakan). */
	const labelled = $derived(pts.length <= 15);
	let hover = $state<number | null>(null);
	const color = SERIES[0].color;
</script>

<div class="relative" bind:clientWidth={cw}>
	<svg viewBox="0 0 {W} {H}" class="block h-auto w-full" aria-hidden="true">
		{#each [y0, (y0 + y1) / 2, y1] as t, i (i)}
			<line
				x1={PAD.l}
				x2={W - PAD.r}
				y1={sy(t)}
				y2={sy(t)}
				class="stroke-grid"
				stroke-dasharray="2 4"
			/>
			<text
				x={PAD.l - 6}
				y={sy(t) + 4}
				text-anchor="end"
				class="fill-muted text-[11px] tabular-nums"
			>
				{fmtTick(t, yf)}
			</text>
		{/each}
		{#each [x0, (x0 + x1) / 2, x1] as t, i (i)}
			<text
				x={sx(t)}
				y={PAD.t + ih + 16}
				text-anchor={i === 0 ? 'start' : i === 2 ? 'end' : 'middle'}
				class="fill-muted text-[11px] tabular-nums"
			>
				{fmtTick(t, xf)}
			</text>
		{/each}
		<text x={PAD.l + iw / 2} y={H - 4} text-anchor="middle" class="fill-muted text-[11.5px]">
			{block.x.label} →
		</text>
		<text
			x={12}
			y={PAD.t + ih / 2}
			text-anchor="middle"
			class="fill-muted text-[11.5px]"
			transform="rotate(-90 12 {PAD.t + ih / 2})"
		>
			{block.y?.label ?? block.series[0]?.name} →
		</text>
		<g class="nd-wipe">
			{#each pts as p, i (i)}
				<!-- area sentuh lebih besar dari titik -->
				<circle
					cx={sx(p.x)}
					cy={sy(p.y)}
					r="12"
					fill="transparent"
					role="presentation"
					onpointerenter={() => (hover = i)}
					onpointerleave={() => (hover = null)}
				/>
				<circle
					cx={sx(p.x)}
					cy={sy(p.y)}
					r={hover === i ? 6 : 4.5}
					style="fill: {color}"
					class="pointer-events-none stroke-surface"
					stroke-width="2"
				/>
				{#if labelled}
					<text
						x={sx(p.x) + 8}
						y={sy(p.y) - 6}
						class="pointer-events-none fill-fg text-[11px] font-medium"
					>
						{p.label}
					</text>
				{/if}
			{/each}
		</g>
	</svg>
	{#if hover !== null && pts[hover]}
		{@const p = pts[hover]}
		<div
			class="nd-glass nd-pop pointer-events-none absolute top-0 z-10 -translate-x-1/2 rounded-[14px] px-3 py-2 text-[12.5px] whitespace-nowrap"
			style="left: {Math.min(85, Math.max(15, (sx(p.x) / W) * 100))}%"
		>
			<p class="font-semibold">{p.label}</p>
			<p class="tabular-nums">
				<span class="text-muted">{block.x.label}</span>
				{fmtValue(p.x, xf)}
			</p>
			<p class="tabular-nums">
				<span class="text-muted">{block.y?.label}</span>
				{fmtValue(p.y, yf)}
			</p>
		</div>
	{/if}
</div>
