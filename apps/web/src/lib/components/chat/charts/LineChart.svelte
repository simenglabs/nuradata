<script lang="ts">
	import {
		axisLabel,
		fmtTick,
		fmtValue,
		fullLabel,
		niceMax,
		seriesColor,
		seriesDash
	} from '../format.js';
	import type { ChartBlock } from '../types.js';

	/** Garis (1–5 seri) atau area (1 seri) dengan sumbu waktu. */
	let { block }: { block: ChartBlock } = $props();
	const uid = $props.id();

	type S = { name: string; key?: string; pts: Map<string, number> };
	const series = $derived<S[]>(
		block.series.map((s) => ({
			name: s.name,
			key: s.key,
			pts: new Map(
				s.points.flatMap((p) =>
					typeof p[0] === 'string' && typeof p[1] === 'number' ? [[p[0], p[1]]] : []
				)
			)
		}))
	);
	const keys = $derived(
		[...new Set(block.series.flatMap((s) => s.points.map((p) => String(p[0]))))].sort()
	);
	const vals = $derived(series.flatMap((s) => [...s.pts.values()]));
	const vMin = $derived(Math.min(...vals));
	const vMax = $derived(Math.max(...vals));
	// Area & jumlah yang memang dekat nol mulai dari nol; harga/indeks yang jauh dari nol
	// diberi ruang 5% agar pergerakannya terlihat.
	const fromZero = $derived(
		block.kind === 'area' || (block.format === 'int' && vMin >= 0 && vMin <= vMax * 0.25)
	);
	const pad = $derived((vMax - vMin || Math.abs(vMax) || 1) * 0.05);
	const yMin = $derived(fromZero ? 0 : vMin - pad);
	const yMax = $derived(fromZero ? niceMax(vMax) : vMax + pad);

	let cw = $state(600);
	const W = $derived(Math.max(260, Math.round(cw)));
	const H = 220;
	const PAD = { t: 12, r: 12, b: 26, l: 54 };
	const iw = $derived(W - PAD.l - PAD.r);
	const ih = H - PAD.t - PAD.b;
	const x = (i: number) => PAD.l + (keys.length > 1 ? (i / (keys.length - 1)) * iw : iw / 2);
	const y = (v: number) => PAD.t + ih - ((v - yMin) / (yMax - yMin || 1)) * ih;
	const ticks = $derived([yMin, (yMin + yMax) / 2, yMax]);
	const xTicks = $derived(
		keys.length > 2
			? [0, Math.floor((keys.length - 1) / 2), keys.length - 1]
			: keys.map((_, i) => i)
	);
	const paths = $derived(
		series.map((s) =>
			keys
				.map((k, i) => [i, s.pts.get(k)] as const)
				.filter((p): p is readonly [number, number] => p[1] !== undefined)
				.map(([i, v], j) => `${j ? 'L' : 'M'}${x(i)} ${y(v)}`)
				.join(' ')
		)
	);
	const area = $derived(
		block.kind === 'area' && paths[0]
			? `${paths[0]} L${x(keys.length - 1)} ${PAD.t + ih} L${x(0)} ${PAD.t + ih} Z`
			: ''
	);

	let hover = $state<number | null>(null);
	let svgEl = $state<SVGSVGElement>();
	function onMove(e: PointerEvent) {
		if (!svgEl || !keys.length) return;
		const r = svgEl.getBoundingClientRect();
		const px = ((e.clientX - r.left) / r.width) * W;
		hover = Math.max(
			0,
			Math.min(keys.length - 1, Math.round(((px - PAD.l) / iw) * (keys.length - 1)))
		);
	}
</script>

<div class="relative" bind:clientWidth={cw}>
	<svg
		bind:this={svgEl}
		viewBox="0 0 {W} {H}"
		class="block h-auto w-full touch-none"
		onpointermove={onMove}
		onpointerleave={() => (hover = null)}
		aria-hidden="true"
	>
		{#each ticks as t, i (i)}
			<line
				x1={PAD.l}
				x2={W - PAD.r}
				y1={y(t)}
				y2={y(t)}
				class="stroke-grid"
				stroke-dasharray={i ? '2 4' : undefined}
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
		{#each xTicks as i (i)}
			<text
				x={x(i)}
				y={H - 6}
				text-anchor={i === 0 ? 'start' : i === keys.length - 1 ? 'end' : 'middle'}
				class="fill-muted text-[11px]"
			>
				{axisLabel(keys[i])}
			</text>
		{/each}
		{#if area}
			<defs>
				<linearGradient id="{uid}-fill" x1="0" y1="0" x2="0" y2="1">
					<stop
						offset="0%"
						style="stop-color: {seriesColor(series[0]?.key, 0)}; stop-opacity: .3"
					/>
					<stop
						offset="100%"
						style="stop-color: {seriesColor(series[0]?.key, 0)}; stop-opacity: 0"
					/>
				</linearGradient>
			</defs>
		{/if}
		<g class="nd-wipe">
			{#if area}<path d={area} fill="url(#{uid}-fill)" />{/if}
			{#each paths as d, i (i)}
				<path
					{d}
					fill="none"
					style="stroke: {seriesColor(series[i].key, i)}"
					stroke-dasharray={series.length > 1 ? seriesDash(i) : undefined}
					stroke-width="2"
					stroke-linejoin="round"
					stroke-linecap="round"
				/>
			{/each}
		</g>
		{#if hover !== null}
			<line
				x1={x(hover)}
				x2={x(hover)}
				y1={PAD.t}
				y2={PAD.t + ih}
				class="stroke-muted"
				stroke-opacity=".5"
			/>
			{#each series as s, i (i)}
				{@const v = s.pts.get(keys[hover])}
				{#if v !== undefined}
					<circle
						cx={x(hover)}
						cy={y(v)}
						r="4"
						style="fill: {seriesColor(s.key, i)}"
						class="stroke-surface"
						stroke-width="2"
					/>
				{/if}
			{/each}
		{/if}
	</svg>
	{#if hover !== null}
		<div
			class="nd-glass nd-pop pointer-events-none absolute top-0 z-10 -translate-x-1/2 rounded-[14px] px-3 py-2 text-[12.5px] whitespace-nowrap"
			style="left: {Math.min(85, Math.max(15, (x(hover) / W) * 100))}%"
		>
			<p class="text-muted">{fullLabel(keys[hover])}</p>
			{#each series as s, i (i)}
				<p class="flex items-center gap-2 tabular-nums">
					<span class="size-2 rounded-full" style="background: {seriesColor(s.key, i)}"></span>
					{#if series.length > 1}<span class="text-muted">{s.name}</span>{/if}
					<span class="font-semibold">
						{fmtValue(s.pts.get(keys[hover]) ?? null, block.format)}
					</span>
				</p>
			{/each}
		</div>
	{/if}
</div>
