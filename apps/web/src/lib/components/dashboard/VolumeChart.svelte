<script lang="ts">
	import { compact, day, dayLong, nf } from './format';

	type Bucket = { key: string; count: number };
	let {
		data,
		label,
		unit,
		series = 'news',
		showDetails = true
	}: {
		data: Bucket[];
		label: string;
		unit: string;
		series?: 'news' | 'social';
		showDetails?: boolean;
	} = $props();
	// Warna identitas series + pola garis (sosial putus-putus) agar tak bergantung warna saja.
	const S = {
		news: { stroke: 'stroke-news', fill: 'fill-news', dash: undefined },
		social: { stroke: 'stroke-social', fill: 'fill-social', dash: '6 4' }
	} as const;
	const st = $derived(S[series]);

	// Lebar viewBox = lebar piksel kontainer: teks sumbu tetap 11px di semua layar.
	let cw = $state(600);
	const W = $derived(Math.max(260, Math.round(cw)));
	const H = $derived(showDetails ? 200 : 128);
	const PAD = $derived({ t: 10, r: 8, b: showDetails ? 24 : 10, l: showDetails ? 40 : 8 });
	const iw = $derived(W - PAD.l - PAD.r);
	const ih = $derived(H - PAD.t - PAD.b);

	const max = $derived(Math.max(1, ...data.map((d) => d.count)));
	// skala "rapi" untuk sumbu Y
	const niceMax = $derived.by(() => {
		const p = 10 ** Math.floor(Math.log10(max));
		return Math.ceil(max / p) * p;
	});
	const x = (i: number) => PAD.l + (data.length > 1 ? (i / (data.length - 1)) * iw : iw / 2);
	const y = (v: number) => PAD.t + ih - (v / niceMax) * ih;
	const line = $derived(data.map((d, i) => `${i ? 'L' : 'M'}${x(i)} ${y(d.count)}`).join(' '));
	const area = $derived(
		data.length ? `${line} L${x(data.length - 1)} ${PAD.t + ih} L${x(0)} ${PAD.t + ih} Z` : ''
	);
	const ticks = $derived([0, niceMax / 2, niceMax]);
	const xLabels = $derived(
		data.length > 2
			? [0, Math.floor((data.length - 1) / 2), data.length - 1]
			: data.map((_, i) => i)
	);

	let hover = $state<number | null>(null);
	let svgEl: SVGSVGElement;
	function onMove(e: PointerEvent) {
		const r = svgEl.getBoundingClientRect();
		const px = ((e.clientX - r.left) / r.width) * W;
		const i = Math.round(((px - PAD.l) / iw) * (data.length - 1));
		hover = Math.max(0, Math.min(data.length - 1, i));
	}
	const parse = (k: string) => new Date(`${k}T00:00:00+07:00`);
	const hd = $derived(!showDetails || hover === null ? null : data[hover]);
	const uid = $props.id();
	// Ganti data → garis digambar ulang dari kiri.
	const sig = $derived(series + data.map((d) => d.count).join(','));
</script>

<figure class="relative" bind:clientWidth={cw}>
	<figcaption class="sr-only">
		{showDetails ? `${label}, jumlah ${unit} per hari` : label}
	</figcaption>
	<svg
		bind:this={svgEl}
		viewBox="0 0 {W} {H}"
		class="block h-auto w-full {showDetails ? 'touch-none' : ''}"
		onpointermove={showDetails ? onMove : undefined}
		onpointerleave={() => (hover = null)}
		aria-hidden="true"
	>
		{#each ticks as t (t)}
			<line
				x1={PAD.l}
				x2={W - PAD.r}
				y1={y(t)}
				y2={y(t)}
				class="stroke-grid"
				stroke-dasharray={t ? '2 4' : undefined}
			/>
			{#if showDetails}
				<text
					x={PAD.l - 6}
					y={y(t) + 4}
					text-anchor="end"
					class="fill-muted text-[11px] tabular-nums"
				>
					{compact.format(t)}
				</text>
			{/if}
		{/each}
		{#if showDetails}
			{#each xLabels as i (i)}
				<text
					x={x(i)}
					y={H - 6}
					text-anchor={i === 0 ? 'start' : i === data.length - 1 ? 'end' : 'middle'}
					class="fill-muted text-[11px]"
				>
					{day.format(parse(data[i].key))}
				</text>
			{/each}
		{/if}
		<defs>
			<linearGradient id="{uid}-fill" x1="0" y1="0" x2="0" y2="1">
				<stop offset="0%" style="stop-color: var(--nd-{series}); stop-opacity: .32" />
				<stop offset="100%" style="stop-color: var(--nd-{series}); stop-opacity: 0" />
			</linearGradient>
		</defs>
		{#key sig}
			<g class="nd-wipe">
				<path d={area} fill="url(#{uid}-fill)" />
				<path
					d={line}
					fill="none"
					class={st.stroke}
					stroke-width="2.25"
					stroke-dasharray={st.dash}
					stroke-linejoin="round"
					stroke-linecap="round"
				/>
			</g>
		{/key}
		{#if hd && hover !== null}
			<!-- Crosshair meluncur halus antar titik -->
			<g class="nd-cross" style="transform: translateX({x(hover)}px)">
				<line x1="0" x2="0" y1={PAD.t} y2={PAD.t + ih} class="stroke-muted" stroke-opacity=".5" />
			</g>
			<g class="nd-cross" style="transform: translate({x(hover)}px, {y(hd.count)}px)">
				<circle r="8" class={st.fill} fill-opacity=".18" />
				<circle r="4.5" class="{st.fill} stroke-surface" stroke-width="2" />
			</g>
		{/if}
	</svg>
	{#if hd && hover !== null}
		<div
			class="nd-glass nd-pop pointer-events-none absolute top-0 z-10 -translate-x-1/2 rounded-[14px] px-3 py-2 text-[13px] whitespace-nowrap transition-[left] duration-150 ease-[var(--nd-ease)]"
			style="left: {Math.min(85, Math.max(15, (x(hover) / W) * 100))}%"
		>
			<p class="text-muted">{dayLong.format(parse(hd.key))}</p>
			<p class="font-semibold tabular-nums">{nf.format(hd.count)} {unit}</p>
		</div>
	{/if}
	<!-- tampilan tabel untuk pembaca layar -->
	<!-- dibungkus div: elemen table mengabaikan tinggi 1px dari sr-only -->
	{#if showDetails}
		<div class="sr-only">
			<table>
				<caption>{label}</caption>
				<thead><tr><th>Tanggal</th><th>Jumlah {unit}</th></tr></thead>
				<tbody>
					{#each data as d (d.key)}<tr><td>{d.key}</td><td>{d.count}</td></tr>{/each}
				</tbody>
			</table>
		</div>
	{/if}
</figure>

<style>
	.nd-cross {
		transition: transform 140ms var(--nd-ease);
	}
	@media (prefers-reduced-motion: reduce) {
		.nd-cross {
			transition: none;
		}
	}
</style>
