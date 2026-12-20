<script lang="ts">
	import { Segmented } from '#lib/components/glass/index.js';
	import { dateId, idr } from './fmt';

	let {
		prices,
		fair = null,
		low = null,
		high = null,
		label
	}: {
		/** [tanggal, close] urut naik */
		prices: [string, number][];
		fair?: number | null;
		low?: number | null;
		high?: number | null;
		label: string;
	} = $props();

	const RANGES = [
		{ value: '6m', label: '6B', months: 6 },
		{ value: '1y', label: '1T', months: 12 },
		{ value: '3y', label: '3T', months: 36 },
		{ value: '5y', label: '5T', months: 60 }
	];
	let range = $state('1y');
	const data = $derived.by(() => {
		const last = prices.at(-1)?.[0];
		if (!last) return [];
		const r = RANGES.find((x) => x.value === range) ?? RANGES[1];
		// Mundur N bulan dari tanggal terakhir (aritmetika bulan, tanpa zona waktu).
		const t = Number(last.slice(0, 4)) * 12 + Number(last.slice(5, 7)) - 1 - r.months;
		const cut = `${Math.floor(t / 12)}-${String((t % 12) + 1).padStart(2, '0')}${last.slice(7)}`;
		return prices.filter(([d]) => d >= cut);
	});

	let cw = $state(600);
	const W = $derived(Math.max(280, Math.round(cw)));
	const H = 240;
	const PAD = { t: 12, r: 10, b: 24, l: 56 };
	const iw = $derived(W - PAD.l - PAD.r);
	const ih = H - PAD.t - PAD.b;

	// Domain Y mencakup harga dan pita harga wajar, dengan ruang 6%.
	const dom = $derived.by(() => {
		const vals = data.map((d) => d[1]);
		for (const v of [fair, low, high]) if (v && v > 0) vals.push(v);
		if (!vals.length) return { min: 0, max: 1 };
		const mn = Math.min(...vals);
		const mx = Math.max(...vals);
		const pad = (mx - mn || mx || 1) * 0.06;
		return { min: Math.max(0, mn - pad), max: mx + pad };
	});
	const x = (i: number) => PAD.l + (data.length > 1 ? (i / (data.length - 1)) * iw : iw / 2);
	const y = (v: number) => PAD.t + ih - ((v - dom.min) / (dom.max - dom.min || 1)) * ih;
	const line = $derived(data.map((d, i) => `${i ? 'L' : 'M'}${x(i)} ${y(d[1])}`).join(' '));
	const ticks = $derived([0, 0.25, 0.5, 0.75, 1].map((f) => dom.min + (dom.max - dom.min) * f));
	const xLabels = $derived(
		data.length > 2 ? [0, Math.floor((data.length - 1) / 2), data.length - 1] : []
	);
	const up = $derived(data.length > 1 && data.at(-1)![1] >= data[0][1]);
	const change = $derived(data.length > 1 ? data.at(-1)![1] / data[0][1] - 1 : null);

	let hover = $state<number | null>(null);
	let svgEl = $state<SVGSVGElement>();
	function onMove(e: PointerEvent) {
		if (!svgEl) return;
		const r = svgEl.getBoundingClientRect();
		const px = ((e.clientX - r.left) / r.width) * W;
		const i = Math.round(((px - PAD.l) / iw) * (data.length - 1));
		hover = Math.max(0, Math.min(data.length - 1, i));
	}
	const hd = $derived(hover === null ? null : data[hover]);
	const axis = new Intl.NumberFormat('id-ID', { notation: 'compact', maximumFractionDigits: 1 });
	const uid = $props.id();
</script>

<div class="mb-3 flex flex-wrap items-center justify-between gap-2">
	<p class="text-[13px] text-muted tabular-nums">
		{#if change !== null}
			Perubahan periode:
			<span class="font-semibold {change >= 0 ? 'text-pos' : 'text-neg'}">
				{change >= 0 ? '+' : ''}{(change * 100).toFixed(1).replace('.', ',')}%
			</span>
		{/if}
	</p>
	<Segmented
		label="Rentang grafik harga"
		value={range}
		items={RANGES.map((r) => ({ value: r.value, label: r.label }))}
		onselect={(v: string) => (range = v)}
	/>
</div>

<figure class="relative" bind:clientWidth={cw}>
	<figcaption class="sr-only">{label}</figcaption>
	{#if data.length}
		<svg
			bind:this={svgEl}
			viewBox="0 0 {W} {H}"
			class="block h-auto w-full touch-none"
			onpointermove={onMove}
			onpointerleave={() => (hover = null)}
			aria-hidden="true"
		>
			{#if low && high && high > low}
				<rect
					x={PAD.l}
					width={iw}
					y={y(high)}
					height={Math.max(1, y(low) - y(high))}
					class="fill-pos"
					fill-opacity=".09"
				/>
			{/if}
			{#each ticks as t, i (i)}
				<line
					x1={PAD.l}
					x2={W - PAD.r}
					y1={y(t)}
					y2={y(t)}
					class="stroke-grid"
					stroke-dasharray="2 4"
				/>
				<text
					x={PAD.l - 6}
					y={y(t) + 4}
					text-anchor="end"
					class="fill-muted text-[11px] tabular-nums"
				>
					{axis.format(t)}
				</text>
			{/each}
			{#each xLabels as i (i)}
				<text
					x={x(i)}
					y={H - 6}
					text-anchor={i === 0 ? 'start' : i === data.length - 1 ? 'end' : 'middle'}
					class="fill-muted text-[11px]"
				>
					{dateId(data[i][0])}
				</text>
			{/each}
			{#if fair}
				<line
					x1={PAD.l}
					x2={W - PAD.r}
					y1={y(fair)}
					y2={y(fair)}
					class="stroke-pos"
					stroke-width="1.5"
					stroke-dasharray="6 4"
				/>
				<text
					x={W - PAD.r - 4}
					y={y(fair) - 6}
					text-anchor="end"
					class="fill-pos text-[11px] font-semibold"
				>
					Wajar {idr(fair)}
				</text>
			{/if}
			<defs>
				<linearGradient id="{uid}-fill" x1="0" y1="0" x2="0" y2="1">
					<stop offset="0%" style="stop-color: var(--nd-news); stop-opacity: .22" />
					<stop offset="100%" style="stop-color: var(--nd-news); stop-opacity: 0" />
				</linearGradient>
			</defs>
			{#key range}
				<g class="nd-wipe">
					<path
						d="{line} L{x(data.length - 1)} {PAD.t + ih} L{x(0)} {PAD.t + ih} Z"
						fill="url(#{uid}-fill)"
					/>
					<path
						d={line}
						fill="none"
						class={up ? 'stroke-news' : 'stroke-neg'}
						stroke-width="2"
						stroke-linejoin="round"
						stroke-linecap="round"
					/>
				</g>
			{/key}
			{#if hd && hover !== null}
				<line
					x1={x(hover)}
					x2={x(hover)}
					y1={PAD.t}
					y2={PAD.t + ih}
					class="stroke-muted"
					stroke-opacity=".5"
				/>
				<circle
					cx={x(hover)}
					cy={y(hd[1])}
					r="4.5"
					class="fill-news stroke-surface"
					stroke-width="2"
				/>
			{/if}
		</svg>
		{#if hd && hover !== null}
			<div
				class="nd-glass nd-pop pointer-events-none absolute top-0 z-10 -translate-x-1/2 rounded-[14px] px-3 py-2 text-[13px] whitespace-nowrap"
				style="left: {Math.min(85, Math.max(15, (x(hover) / W) * 100))}%"
			>
				<p class="text-muted">{dateId(hd[0])}</p>
				<p class="font-semibold tabular-nums">{idr(hd[1])}</p>
				{#if fair}
					<p class="text-[12px] text-muted tabular-nums">
						{hd[1] <= fair ? 'Di bawah' : 'Di atas'} wajar {Math.abs(
							(hd[1] / fair - 1) * 100
						).toFixed(0)}%
					</p>
				{/if}
			</div>
		{/if}
	{:else}
		<p class="py-10 text-center text-[13px] text-muted">Belum ada riwayat harga.</p>
	{/if}
</figure>
