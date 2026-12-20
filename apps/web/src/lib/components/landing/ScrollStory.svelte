<script lang="ts">
	import { onMount } from 'svelte';
	import Activity from '@lucide/svelte/icons/activity';
	import ArrowDown from '@lucide/svelte/icons/arrow-down';
	import ArrowDownRight from '@lucide/svelte/icons/arrow-down-right';
	import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
	import ChartNoAxesCombined from '@lucide/svelte/icons/chart-no-axes-combined';
	import FileText from '@lucide/svelte/icons/file-text';
	import MapPin from '@lucide/svelte/icons/map-pin';
	import SignalCanvas from './SignalCanvas.svelte';
	import { issue, peak, regions, sources, totalNews, totalSocial } from './story-data.js';

	const chapters = [
		{ label: 'Sinyal', icon: Activity, poster: 'orbit' },
		{
			label: 'Tren',
			icon: ChartNoAxesCombined,
			poster: 'understand',
			title: 'Lihat kapan isu mulai naik.',
			body: 'Ikuti percakapan tentang mobilitas Jakarta selama tujuh hari. Berita dan unggahan sosial sama-sama memuncak pada 16 Mei, saat jadwal perjalanan berubah.'
		},
		{
			label: 'Wilayah',
			icon: MapPin,
			poster: 'globe',
			title: 'Temukan wilayah yang paling sering disebut.',
			body: 'Jakarta menempati urutan pertama, disusul Bekasi, Tangerang, dan Depok. Sebaran ini mengikuti lokasi yang disebut di dalam dokumen.'
		},
		{
			label: 'Sumber',
			icon: FileText,
			poster: 'deliver',
			title: 'Buka bukti di balik angkanya.',
			body: 'Telusuri lonjakan ke berita mengenai penyesuaian jadwal dan percakapan penumpang pada pagi yang sama.'
		}
	] as const;
	const [, ...details] = chapters;

	let section: HTMLElement;
	let scenes: HTMLElement[] = [];
	let progress = $state(0);
	let enhanced = $state(false);
	let scrollDriven = $state(false);
	const active = $derived(Math.round(progress));
	const current = $derived(chapters[active]);

	function select(index: number) {
		if (scrollDriven) {
			scenes[index]?.scrollIntoView({ block: 'center', behavior: 'smooth' });
		} else {
			progress = index;
		}
	}

	onMount(() => {
		const mode = matchMedia('(min-width: 64rem) and (prefers-reduced-motion: no-preference)');
		let frame = 0;

		function update() {
			frame = 0;
			if (!scrollDriven) return;
			const focus = window.innerHeight * 0.5;
			const centers = scenes.map((element) => {
				const { top, height } = element.getBoundingClientRect();
				return top + height / 2;
			});
			const next = centers.findIndex((center) => center > focus);
			if (next === -1) progress = chapters.length - 1;
			else if (next === 0) progress = 0;
			else {
				const start = centers[next - 1];
				progress = next - 1 + (focus - start) / Math.max(1, centers[next] - start);
			}
		}

		function schedule() {
			if (scrollDriven && !frame) frame = requestAnimationFrame(update);
		}

		function updateMode() {
			scrollDriven = mode.matches;
			if (scrollDriven) schedule();
			else progress = Math.round(progress);
		}

		enhanced = true;
		updateMode();
		const resize = new ResizeObserver(schedule);
		resize.observe(section);
		window.addEventListener('scroll', schedule, { passive: true });
		window.addEventListener('resize', schedule, { passive: true });
		mode.addEventListener('change', updateMode);

		return () => {
			cancelAnimationFrame(frame);
			resize.disconnect();
			window.removeEventListener('scroll', schedule);
			window.removeEventListener('resize', schedule);
			mode.removeEventListener('change', updateMode);
		};
	});
</script>

<section class="story" bind:this={section} aria-labelledby="landing-title">
	<div class="story-layout" class:enhanced class:scroll-driven={scrollDriven}>
		<div class="hero-copy" bind:this={scenes[0]}>
			<p class="hero-kicker"><span></span> Media &amp; Social Intelligence</p>
			<h1 id="landing-title">Dari percakapan <em>ke keputusan.</em></h1>
			<p class="hero-lead">
				Pantau berita dan media sosial, pahami apa yang mendorong perubahan, lalu telusuri setiap
				temuan sampai ke sumbernya.
			</p>
			<div class="hero-actions">
				<a class="hero-primary" href="#tantangan">Minta demo <ArrowUpRight size={17} /></a>
				<a class="hero-secondary" href="#platform">Lihat platform <ArrowDown size={17} /></a>
			</div>
			<a class="scroll-cue" href="#lanjut-cerita">
				<span class="scroll-icon"><ArrowDown size={16} /></span>
				Ikuti satu isu
			</a>
		</div>

		<div id="cerita" class="stage-track">
			<div class="stage">
				<div class="stage-head">
					<div class="stage-topic">
						<span class="topic-icon"><current.icon size={17} strokeWidth={1.7} /></span>
						<div>
							<p class="stage-eyebrow">Isu yang dipantau</p>
							<p class="issue">{issue}</p>
						</div>
					</div>
					<span class="demo-label">Data ilustratif</span>
				</div>

				<div class="stage-visual">
					<SignalCanvas {progress} poster={current.poster} />
					<span class="crosshair top-left" aria-hidden="true"></span>
					<span class="crosshair top-right" aria-hidden="true"></span>
					<span class="crosshair bottom-left" aria-hidden="true"></span>
					<span class="crosshair bottom-right" aria-hidden="true"></span>
					<div class="visual-label">
						<span></span>
						{#if active === 0}12–18 Mei
						{:else if active === 1}Puncak · {peak.day}
						{:else if active === 2}Jabodetabek
						{:else}Dokumen · {sources[0].id}{/if}
					</div>
				</div>

				{#key active}
					<div class="stage-readout">
						{#if active === 0}
							<p><strong>{totalNews}</strong> artikel</p>
							<p><strong>{totalSocial}</strong> unggahan</p>
						{:else if active === 1}
							<p><strong>{peak.news + peak.social}</strong> sebutan dalam sehari</p>
							<p class="series-legend">
								<span>Berita</span><span>Media sosial</span>
							</p>
						{:else if active === 2}
							<p><strong>{regions[0].count}</strong> sebutan Jakarta</p>
						{:else}
							<p><strong>{sources.length}</strong> contoh dokumen</p>
						{/if}
					</div>
				{/key}

				<div class="chapter-controls" role="group" aria-label="Tahap penelusuran">
					{#each chapters as chapter, index (chapter.label)}
						<button type="button" aria-pressed={active === index} onclick={() => select(index)}>
							<chapter.icon size={15} strokeWidth={1.75} />
							{chapter.label}
						</button>
					{/each}
					<span class="chapter-meter" aria-hidden="true">
						<span style:transform={'scaleX(' + (progress + 1) / chapters.length + ')'}></span>
					</span>
				</div>
			</div>
		</div>

		{#each details as chapter, index (chapter.label)}
			<article
				id={index === 0 ? 'lanjut-cerita' : undefined}
				class="story-chapter"
				class:current={active === index + 1}
				bind:this={scenes[index + 1]}
			>
				<div class="chapter-copy">
					<p class="hero-kicker"><span></span> {chapter.label}</p>
					<h2>{chapter.title}</h2>
					<p class="hero-lead">{chapter.body}</p>
					{#if chapter.label === 'Wilayah'}
						<ul class="region-list" aria-label="Jumlah sebutan per wilayah">
							{#each regions as region (region.name)}
								<li>{region.name} <strong>{region.count}</strong></li>
							{/each}
						</ul>
					{:else if chapter.label === 'Sumber'}
						<a class="hero-secondary chapter-link" href="#sumber">
							Buka dokumen contoh <ArrowDownRight size={17} />
						</a>
					{/if}
				</div>
			</article>
		{/each}
	</div>
</section>

<style>
	.story {
		background: radial-gradient(ellipse at 76% 18rem, #20254f 0%, transparent 35rem), #0b1020;
		color: #f5f7ff;
	}
	.story-layout {
		width: min(100% - 2rem, 1240px);
		margin-inline: auto;
		display: grid;
		gap: 1.25rem;
		padding-block: 2.75rem 2rem;
	}
	.hero-copy,
	.story-chapter {
		min-width: 0;
	}
	.hero-kicker {
		display: flex;
		align-items: center;
		gap: 0.58rem;
		color: #b4befb;
		font-size: 0.72rem;
		font-weight: 650;
		letter-spacing: 0.125em;
		text-transform: uppercase;
	}
	.hero-kicker span,
	.visual-label span {
		width: 0.45rem;
		height: 0.45rem;
		border-radius: 50%;
		background: #a4a8ff;
		box-shadow: 0 0 13px #a4a8ff;
	}
	h1,
	h2 {
		margin-top: 1rem;
		font-weight: 580;
		line-height: 0.99;
		letter-spacing: -0.075em;
		text-wrap: balance;
	}
	h1 {
		max-width: 13ch;
		font-size: clamp(3.15rem, 6.15vw, 5.55rem);
	}
	h1 em {
		display: block;
		color: #b8b7ff;
		font-style: normal;
	}
	h2 {
		max-width: 15ch;
		font-size: clamp(2.35rem, 4.55vw, 4.15rem);
	}
	.hero-lead {
		margin-top: 1.3rem;
		max-width: 40ch;
		color: #bbc4dc;
		font-size: clamp(0.95rem, 1.4vw, 1.11rem);
		line-height: 1.65;
	}
	.hero-actions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.65rem;
		margin-top: 1.65rem;
	}
	.hero-primary,
	.hero-secondary {
		display: inline-flex;
		min-height: 2.875rem;
		align-items: center;
		gap: 0.7rem;
		width: fit-content;
		padding-inline: 0.95rem;
		border: 1px solid #ffffff39;
		border-radius: 0.6rem;
		font-size: 0.82rem;
		font-weight: 650;
		transition: background-color 180ms;
	}
	.hero-primary {
		background: #b9b9ff;
		color: #10132b;
		border-color: transparent;
	}
	.hero-primary:hover {
		background: #d6d4ff;
	}
	.hero-secondary:hover {
		background: #ffffff15;
	}
	.scroll-cue {
		display: none;
		align-items: center;
		gap: 0.7rem;
		width: fit-content;
		margin-top: clamp(2rem, 7svh, 5rem);
		color: #bbc4dc;
		font-size: 0.76rem;
	}
	.scroll-icon {
		display: grid;
		place-items: center;
		width: 2rem;
		height: 2rem;
		border: 1px solid #ffffff32;
		border-radius: 50%;
	}
	.stage-track {
		min-width: 0;
		scroll-margin-top: 5.5rem;
	}
	.stage {
		overflow: hidden;
		border: 1px solid #abb6ff43;
		border-radius: 1.1rem;
		background: #10182c;
		box-shadow: 0 28px 80px -30px #000b;
	}
	.stage-head,
	.stage-topic {
		display: flex;
		align-items: center;
		gap: 0.65rem;
	}
	.stage-head {
		justify-content: space-between;
		padding: 0.8rem 1rem;
		border-bottom: 1px solid #9eaff12a;
	}
	.topic-icon {
		display: grid;
		place-items: center;
		flex: none;
		width: 2.15rem;
		height: 2.15rem;
		border: 1px solid #aeb4ff4d;
		border-radius: 0.55rem;
		background: #aeb4ff19;
		color: #c3c9ff;
	}
	.stage-eyebrow {
		color: #a7b4ce;
		font-size: 0.64rem;
	}
	.issue {
		font-size: 0.87rem;
		font-weight: 650;
	}
	.demo-label {
		color: #b7c1db;
		font-size: 0.68rem;
		white-space: nowrap;
	}
	.stage-visual {
		position: relative;
	}
	.crosshair {
		position: absolute;
		width: 0.7rem;
		height: 0.7rem;
		border: 0 solid #b8c5fa85;
		pointer-events: none;
	}
	.top-left {
		inset: 0.85rem auto auto 0.85rem;
		border-width: 1px 0 0 1px;
	}
	.top-right {
		inset: 0.85rem 0.85rem auto auto;
		border-width: 1px 1px 0 0;
	}
	.bottom-left {
		inset: auto auto 0.85rem 0.85rem;
		border-width: 0 0 1px 1px;
	}
	.bottom-right {
		inset: auto 0.85rem 0.85rem auto;
		border-width: 0 1px 1px 0;
	}
	.visual-label {
		position: absolute;
		bottom: 1.1rem;
		left: 1.6rem;
		display: flex;
		align-items: center;
		gap: 0.45rem;
		padding: 0.25rem 0.52rem;
		border: 1px solid #a8baff40;
		border-radius: 0.3rem;
		background: #0b1224;
		color: #d6ddf4;
		font-family: ui-monospace, monospace;
		font-size: 0.63rem;
	}
	.visual-label span {
		width: 0.36rem;
		height: 0.36rem;
	}
	.stage-readout {
		display: flex;
		min-height: 3rem;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.2rem 1rem;
		padding: 0.45rem 1rem;
		border-top: 1px solid #a8baff28;
		color: #aebbd6;
		font-size: 0.77rem;
	}
	.stage-readout strong {
		margin-right: 0.14rem;
		color: #f1f4ff;
		font-size: 1.16rem;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}
	.series-legend {
		display: flex;
		gap: 0.65rem;
		font-size: 0.68rem;
	}
	.series-legend span {
		display: inline-flex;
		align-items: center;
		gap: 0.28rem;
	}
	.series-legend span::before {
		content: '';
		width: 0.4rem;
		height: 0.4rem;
		border-radius: 50%;
		background: #60dbec;
	}
	.series-legend span + span::before {
		background: #a4a0ff;
	}

	.chapter-controls {
		position: relative;
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		border-top: 1px solid #a8baff28;
	}
	.story-layout:not(.enhanced) .chapter-controls {
		visibility: hidden;
	}
	.chapter-controls button {
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 0.34rem;
		min-height: 2.75rem;
		color: #abb8d2;
		font-size: 0.69rem;
		font-weight: 590;
		cursor: pointer;
		transition:
			background-color 180ms,
			color 180ms;
	}
	.chapter-controls button + button {
		border-left: 1px solid #a8baff20;
	}
	.chapter-controls button:focus-visible {
		outline-offset: -3px;
	}
	.chapter-controls button:hover,
	.chapter-controls button[aria-pressed='true'] {
		background: #a5abff19;
		color: #e5e8ff;
	}
	.chapter-meter {
		position: absolute;
		inset: auto 0 0;
		height: 2px;
		pointer-events: none;
	}
	.chapter-meter span {
		display: block;
		height: 100%;
		background: #a4a8ff;
		transform-origin: left;
	}
	.story-chapter {
		padding-block: 0.7rem 1rem;
	}
	.enhanced:not(.scroll-driven) .story-chapter:not(.current) {
		display: none;
	}
	.region-list {
		display: grid;
		max-width: 25rem;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.4rem;
		margin-top: 1.3rem;
	}
	.region-list li {
		display: flex;
		justify-content: space-between;
		gap: 0.35rem;
		padding: 0.43rem 0.55rem;
		border: 1px solid #a8baff36;
		border-radius: 0.4rem;
		color: #c0c9df;
		font-size: 0.75rem;
	}
	.region-list strong {
		color: #e3e7ff;
	}
	.chapter-link {
		margin-top: 1.3rem;
	}
	@media (min-width: 40rem) {
		.story-layout {
			width: min(100% - 3rem, 1240px);
		}
		.stage-head {
			padding: 1rem 1.15rem;
		}
		.chapter-controls button {
			font-size: 0.8rem;
		}
	}
	@media (prefers-reduced-motion: no-preference) {
		.hero-copy > :is(h1, .hero-lead, .hero-actions) {
			animation: copy-in 650ms var(--nd-ease) both;
		}
		.hero-copy > .hero-lead {
			animation-delay: 90ms;
		}
		.hero-copy > .hero-actions {
			animation-delay: 150ms;
		}
		.stage-readout {
			animation: copy-in 300ms var(--nd-ease) both;
		}
	}
	@media (min-width: 64rem) {
		.story-layout {
			width: min(100% - 4rem, 1240px);
			grid-template-columns: minmax(0, 0.87fr) minmax(0, 1.13fr);
			column-gap: clamp(2rem, 5vw, 5rem);
			row-gap: 0;
			padding-top: 0;
		}
		.hero-copy,
		.story-chapter {
			grid-column: 1;
			align-content: center;
		}
		.hero-copy {
			min-height: clamp(38rem, calc(100svh - 5.5rem), 55rem);
		}
		.scroll-driven .scroll-cue {
			display: inline-flex;
		}
		.stage-track {
			grid-column: 2;
			grid-row: 1 / span 4;
			padding-top: clamp(2rem, 13svh, 9rem);
		}
		.story-chapter {
			min-height: 18rem;
		}
		.scroll-driven .story-chapter {
			min-height: clamp(24rem, 77svh, 50rem);
		}
		.scroll-driven .stage {
			position: sticky;
			top: clamp(5.7rem, 12svh, 8rem);
		}
		.story-layout:not(.scroll-driven) .stage-track {
			grid-row: 1 / span 2;
		}
	}
	@media (min-width: 75rem) {
		h1 em {
			white-space: nowrap;
			font-size: 0.94em;
		}
	}

	@keyframes copy-in {
		from {
			opacity: 0;
			transform: translateY(0.65rem);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}
</style>
