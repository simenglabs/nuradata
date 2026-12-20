<script lang="ts">
	import Activity from '@lucide/svelte/icons/activity';
	import Globe from '@lucide/svelte/icons/globe';
	import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
	import MapPin from '@lucide/svelte/icons/map-pin';
	import Newspaper from '@lucide/svelte/icons/newspaper';
	import ScanSearch from '@lucide/svelte/icons/scan-search';
	import Navbar from '#lib/components/landing/Navbar.svelte';
	import Footer from '#lib/components/landing/Footer.svelte';
	import DashboardMock from '#lib/components/landing/DashboardMock.svelte';
	import ChallengeForm from '#lib/components/landing/ChallengeForm.svelte';
	import Pricing from '#lib/components/landing/Pricing.svelte';
	import ScrollStory from '#lib/components/landing/ScrollStory.svelte';
	import SourceDemo from '#lib/components/landing/SourceDemo.svelte';
	import Glass from '#lib/components/glass/Glass.svelte';
	import Asset3D, { type Asset3DName } from '#lib/components/ui/Asset3D.svelte';
	import { PREF_COOKIES, savePref, type Theme } from '#lib/prefs.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	let theme = $derived(data.theme);

	$effect(() => {
		const root = document.documentElement;
		root.dataset.theme = theme;
		root.dataset.transparency = data.reducedTransparency ? 'reduced' : '';
		return () => {
			root.dataset.theme = '';
			root.dataset.transparency = '';
		};
	});

	function setTheme(value: Theme) {
		theme = value;
		savePref(PREF_COOKIES.theme, value);
	}

	const capabilities = [
		{
			title: 'Berita',
			body: 'Ikuti perkembangan isu dari media nasional dan regional.',
			icon: Newspaper
		},
		{
			title: 'Media sosial',
			body: 'Lihat tren percakapan dan distribusi sentimennya.',
			icon: Activity
		},
		{
			title: 'Entitas & emiten',
			body: 'Telusuri tokoh, organisasi, dan emiten yang sering disebut.',
			icon: ScanSearch
		},
		{
			title: 'Geospasial',
			body: 'Lihat wilayah yang disebut, dari provinsi sampai kabupaten dan kota.',
			icon: MapPin
		}
	];

	const steps: { key: string; title: string; body: string; asset: Asset3DName }[] = [
		{
			key: 'Kumpulkan',
			title: 'Semua sumber, satu tempat',
			body: 'Berita dan percakapan sosial dikumpulkan secara otomatis.',
			asset: 'collect'
		},
		{
			key: 'Pahami',
			title: 'Kenali topik dan sentimen',
			body: 'AI membantu mengenali nada, topik, dan pihak yang terlibat.',
			asset: 'understand'
		},
		{
			key: 'Sampaikan',
			title: 'Telusuri temuan ke sumbernya',
			body: 'Lihat hasil di dashboard dan buka dokumen sumber saat perlu konteks tambahan.',
			asset: 'deliver'
		}
	];
</script>

<svelte:head>
	<title>Nuradata 360 — Media & social intelligence berbasis AI</title>
	<meta
		name="description"
		content="Pantau berita dan percakapan sosial, telusuri sentimen, entitas, dan wilayah dalam satu platform."
	/>
</svelte:head>

<div class="nd-app landing min-h-dvh">
	<a
		href="#konten"
		class="sr-only z-[60] rounded-lg bg-primary px-3 py-2 text-on-primary focus:not-sr-only focus:fixed focus:top-3 focus:left-3"
	>
		Lewati ke konten
	</a>
	<Navbar {theme} onTheme={setTheme} />

	<main id="konten" tabindex="-1" class="outline-none">
		<ScrollStory />

		<div class="coverage">
			<div class="landing-wrap coverage-inner">
				<p class="flex items-center gap-2 font-medium">
					<Globe size={18} strokeWidth={1.75} class="text-primary" aria-hidden="true" />
					Pemantauan di seluruh Indonesia
				</p>
				<ul aria-label="Cakupan sumber">
					<li>Media nasional</li>
					<li>Media regional</li>
					<li>Media sosial</li>
				</ul>
			</div>
		</div>

		<section id="platform" class="landing-wrap landing-section">
			<div class="platform-grid">
				<div class="section-copy">
					<p class="section-label">Platform</p>
					<h2>Semua sinyal dalam satu platform.</h2>
					<p class="section-lead">
						Lihat perkembangan isu, pihak yang terlibat, sentimen, dan wilayah yang disebut.
					</p>
					<a class="section-link" href="#sumber">
						Coba penelusuran sumber <ArrowUpRight size={16} aria-hidden="true" />
					</a>
				</div>
				<div class="reveal min-w-0">
					<DashboardMock />
				</div>
			</div>
			<ul class="capabilities reveal">
				{#each capabilities as capability (capability.title)}
					<li>
						<capability.icon size={22} strokeWidth={1.65} class="text-primary" aria-hidden="true" />
						<h3>{capability.title}</h3>
						<p>{capability.body}</p>
					</li>
				{/each}
			</ul>
		</section>

		<section id="mengapa" class="proof">
			<div class="landing-wrap landing-section">
				<div id="sumber" class="section-copy proof-heading">
					<p class="section-label">Penelusuran sumber</p>
					<h2>Periksa bukti di balik jawaban.</h2>
					<p class="section-lead">
						Pilih pertanyaan tentang mobilitas Jakarta, lalu buka rujukannya. Jawaban dan dokumen di
						bawah memakai data ilustratif.
					</p>
				</div>
				<SourceDemo />
			</div>
		</section>

		<section id="cara-kerja" class="landing-wrap landing-section">
			<div class="section-copy">
				<p class="section-label">Cara kerja</p>
				<h2>Dari sumber ke temuan.</h2>
			</div>
			<ol class="workflow reveal">
				{#each steps as step (step.key)}
					<li>
						<div class="workflow-art"><Asset3D name={step.asset} class="w-36 sm:w-44" /></div>
						<div class="workflow-copy">
							<p class="section-label">{step.key}</p>
							<h3>{step.title}</h3>
							<p>{step.body}</p>
						</div>
					</li>
				{/each}
			</ol>
		</section>

		<section id="harga" class="landing-wrap landing-section">
			<div class="section-copy">
				<p class="section-label">Harga</p>
				<h2>Pilih paket sesuai kebutuhan.</h2>
				<p class="section-lead">
					Mulai gratis, upgrade kapan saja. Pembayaran manual lewat Telegram, paket aktif setelah
					dikonfirmasi admin.
				</p>
			</div>
			<div class="reveal">
				<Pricing loggedIn={!!data.user} />
			</div>
		</section>

		<section id="tantangan" class="contact">
			<div class="landing-wrap landing-section">
				<Glass material="thick" class="rounded-[24px] p-5 sm:p-9">
					<ChallengeForm />
				</Glass>
			</div>
		</section>
	</main>

	<Footer />
</div>

<style>
	.landing {
		background: light-dark(#f5f6fb, #0b1020);
	}
	.landing-wrap {
		width: min(100% - 2rem, 1240px);
		margin-inline: auto;
	}
	.landing-section {
		padding-block: clamp(3.5rem, 8.5vw, 8rem);
	}
	section[id],
	#sumber {
		scroll-margin-top: 4.75rem;
	}
	.coverage {
		background: var(--nd-surface);
		border-block: 1px solid var(--nd-line);
	}
	.coverage-inner,
	.coverage ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.55rem 1.25rem;
		align-items: center;
	}
	.coverage-inner {
		justify-content: space-between;
		padding-block: 1.05rem;
	}
	.coverage li {
		color: var(--nd-muted);
		font-size: 0.77rem;
	}
	.section-label {
		color: var(--nd-primary);
		font-size: 0.72rem;
		font-weight: 700;
		letter-spacing: 0.115em;
		text-transform: uppercase;
	}
	.section-copy h2 {
		margin-top: 0.8rem;
		max-width: 16ch;
		font-size: clamp(2.6rem, 6.2vw, 5.15rem);
		font-weight: 580;
		letter-spacing: -0.068em;
		line-height: 0.99;
		text-wrap: balance;
	}
	.section-lead {
		margin-top: 1.1rem;
		max-width: 43ch;
		color: var(--nd-muted);
		font-size: 1rem;
		line-height: 1.65;
	}
	.section-link {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		margin-top: 1.25rem;
		color: var(--nd-primary);
		font-weight: 650;
	}
	.section-link:hover {
		text-decoration: underline;
	}
	.platform-grid {
		display: grid;
		align-items: center;
		gap: 1.75rem;
	}
	.capabilities,
	.workflow {
		display: grid;
		gap: 0.8rem;
		margin-top: clamp(1.5rem, 4vw, 3.5rem);
	}
	.capabilities li,
	.workflow li {
		min-width: 0;
		border: 1px solid var(--nd-line);
		border-radius: 0.95rem;
		background: var(--nd-surface);
	}
	.capabilities li {
		padding: 1.2rem;
	}
	.capabilities h3,
	.workflow h3 {
		margin-top: 0.6rem;
		font-size: 1.03rem;
		font-weight: 670;
	}
	.capabilities li p,
	.workflow-copy > p:last-child {
		margin-top: 0.3rem;
		color: var(--nd-muted);
		line-height: 1.6;
	}
	.proof {
		color: #f5f7ff;
		background: radial-gradient(ellipse at 75% 0%, #242447, transparent 60%), #0b1020;
	}
	.proof-heading {
		margin-bottom: 2rem;
	}
	.proof .section-label {
		color: #b7b9ff;
	}
	.proof .section-lead {
		color: #c4cde4;
	}
	.workflow li {
		overflow: hidden;
	}
	.workflow-art {
		display: grid;
		place-items: center;
		min-height: 9rem;
		background:
			radial-gradient(ellipse at 50% 55%, #8377ff40, transparent 70%),
			radial-gradient(circle, #9796db41 0.75px, transparent 0.95px) 0 0 / 16px 16px,
			var(--nd-raised-solid);
	}
	.workflow-copy {
		padding: 1.15rem;
	}
	.contact {
		background:
			radial-gradient(ellipse at 12% 20%, #9286fa90, transparent 65%),
			linear-gradient(130deg, #41458e, #252953);
	}
	@media (min-width: 40rem) {
		.landing-wrap {
			width: min(100% - 3rem, 1240px);
		}
		.capabilities {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (min-width: 48rem) {
		.workflow {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}
	@media (min-width: 64rem) {
		.landing-wrap {
			width: min(100% - 4rem, 1240px);
		}
		.platform-grid {
			grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.2fr);
		}
		.capabilities {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}
	}
	@media (prefers-reduced-motion: no-preference) {
		@supports (animation-timeline: view()) {
			.reveal {
				animation: section-in linear both;
				animation-timeline: view();
				animation-range: entry 2% entry 65%;
			}
		}
	}
	@keyframes section-in {
		from {
			opacity: 0.55;
			transform: translateY(1.1rem);
		}
	}
</style>
