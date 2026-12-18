<script lang="ts">
	import Navbar from '#lib/components/landing/Navbar.svelte';
	import Footer from '#lib/components/landing/Footer.svelte';
	import HeroGraphic from '#lib/components/landing/HeroGraphic.svelte';
	import DashboardMock from '#lib/components/landing/DashboardMock.svelte';
	import ChallengeForm from '#lib/components/landing/ChallengeForm.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Asset3D, { type Asset3DName } from '#lib/components/ui/Asset3D.svelte';

	const sources = ['Berita daring', 'Media sosial', 'Media nasional', 'Media regional'];

	const steps: { key: string; title: string; body: string; flow: string; asset: Asset3DName }[] = [
		{
			key: 'Kumpulkan',
			title: 'Semua sumber, satu tempat',
			body: 'Berita dan percakapan sosial dikumpulkan secara otomatis.',
			flow: 'Data mengalir',
			asset: 'collect'
		},
		{
			key: 'Pahami',
			title: 'Dibaca oleh AI',
			body: 'Nada, topik, dan pihak yang terlibat dikenali untuk Anda.',
			flow: 'Model belajar',
			asset: 'understand'
		},
		{
			key: 'Sampaikan',
			title: 'Wawasan siap pakai',
			body: 'Hasilnya tersaji jelas, siap untuk keputusan.',
			flow: 'Wawasan siap',
			asset: 'deliver'
		}
	];

	const stats = [
		{ v: '360°', k: 'sudut pandang', d: 'Berita dan media sosial dalam satu gambaran.' },
		{ v: '1 layar', k: 'untuk semua tim', d: 'Semua orang melihat situasi yang sama.' },
		{ v: '2 klik', k: 'menuju jawaban', d: 'Dari pertanyaan ke wawasan, tanpa menunggu.' }
	];

	const capabilities = [
		{ t: 'Sentimen', d: 'Tahu nada pembicaraan.' },
		{ t: 'Isu & tokoh', d: 'Tahu siapa dan apa yang dibicarakan.' },
		{ t: 'Sinyal pasar', d: 'Tahu dampaknya bagi bisnis Anda.' }
	];
</script>

<svelte:head>
	<title>Nuradata 360 — Media & social intelligence berbasis AI</title>
	<meta
		name="description"
		content="Pantau berita dan percakapan sosial dalam satu platform, untuk keputusan yang lebih cepat."
	/>
</svelte:head>

<Navbar />

<main>
	<!-- ============ HERO (gelap) ============ -->
	<section class="section-x bg-ink-900 pt-[72px] text-alabaster-200">
		<div class="container-site">
			<div class="grid items-center gap-12 pt-16 pb-16 lg:grid-cols-2 lg:gap-[4%] lg:pt-24">
				<div>
					<p class="eyebrow text-forest-300">AI untuk media & social intelligence</p>
					<h1 class="heading-display mt-5 text-white">Dengar semua percakapan, dari satu layar.</h1>
					<p class="lead mt-6 max-w-xl text-alabaster-200">
						Lihat gambaran lengkap reputasi dan isu Anda, hanya dengan 2 klik.
					</p>
					<div class="mt-8 flex flex-wrap items-center gap-2">
						<Button variant="light" href="#platform">Lihat platform</Button>
						<Button variant="link-light" href="#tantangan" class="pl-7">Minta demo</Button>
					</div>
				</div>
				<HeroGraphic />
			</div>

			<!-- strip sumber -->
			<div
				class="rule-forest flex flex-col gap-4 border-t py-6 md:flex-row md:items-center md:gap-[2%]"
			>
				<p class="text-lg text-alabaster-200 md:w-[30%]">
					Memantau percakapan di seluruh Indonesia
				</p>
				<div class="relative overflow-hidden md:w-[70%]">
					<div class="flex w-max animate-flow gap-10" style="--flow-distance: -50%">
						{#each [...sources, ...sources] as s, i (i)}
							<span
								class="font-label text-lg font-semibold tracking-[0.08em] whitespace-nowrap text-alabaster-400 uppercase"
							>
								{s}
							</span>
						{/each}
					</div>
					<div
						class="pointer-events-none absolute inset-y-0 left-0 w-12 bg-gradient-to-r from-ink-900"
					></div>
					<div
						class="pointer-events-none absolute inset-y-0 right-0 w-12 bg-gradient-to-l from-ink-900"
					></div>
				</div>
			</div>
		</div>
	</section>

	<!-- ============ PLATFORM (terang) ============ -->
	<section id="platform" class="section-x scroll-mt-20 bg-alabaster-100">
		<div class="container-site flex flex-col gap-16 py-24 lg:gap-20 lg:py-[120px]">
			<div class="grid items-end gap-8 lg:grid-cols-2">
				<div>
					<p class="eyebrow text-forest-600">Platform kami</p>
					<h2 class="heading-1 mt-4 text-ink-900">Satu platform untuk semua percakapan.</h2>
				</div>
				<p class="lead text-ink-800">
					Apa yang dibicarakan, siapa yang terlibat, dan bagaimana nadanya.
				</p>
			</div>
			<DashboardMock />
			<div
				class="rule-forest grid gap-px overflow-hidden rounded-md border bg-forest-500/40 sm:grid-cols-3"
			>
				{#each capabilities as c (c.t)}
					<div class="bg-alabaster-100 p-6">
						<p class="eyebrow text-forest-600">{c.t}</p>
						<p class="mt-3 text-ink-800">{c.d}</p>
					</div>
				{/each}
			</div>
			<div class="flex justify-center">
				<Button variant="ghost" href="#cara-kerja">Cara kerjanya</Button>
			</div>
		</div>
	</section>

	<!-- ============ CARA KERJA (alabaster gelap, garis grid) ============ -->
	<section id="cara-kerja" class="section-x scroll-mt-20 bg-alabaster-300">
		<div class="container-site">
			<div
				class="border-x border-b border-forest-500 px-5 pt-24 pb-16 sm:px-8 lg:pt-[120px] lg:pb-20"
			>
				<p class="eyebrow text-forest-600">Bagaimana cara kerjanya?</p>
				<div class="mt-4 grid gap-6 lg:grid-cols-2">
					<h2 class="heading-1 text-ink-900">Dari data, ke model, ke keputusan.</h2>
					<p class="lead text-ink-800">Temukan isu dan peluang sebelum menjadi besar.</p>
				</div>
			</div>
			{#each steps as s, i (s.key)}
				<div class="flex border-x border-b border-forest-500">
					<div class="hidden w-1/4 p-8 md:block">
						<p class="dots font-label text-sm tracking-wider text-forest-600 uppercase">{s.flow}</p>
						<Asset3D name={s.asset} class="mx-auto mt-2 w-full max-w-44" />
					</div>
					<div
						class="grid w-full gap-4 p-5 sm:p-8 md:w-3/4 md:grid-cols-[1fr_2fr] md:border-l md:border-forest-500"
					>
						<div>
							<Asset3D name={s.asset} class="-ml-2 w-28 md:hidden" />
							<p class="font-label text-sm font-semibold text-forest-600">0{i + 1}</p>
							<p
								class="mt-1 font-label text-3xl font-semibold tracking-[0.08em] text-ink-900 uppercase"
							>
								{s.key}
							</p>
						</div>
						<div>
							<h3 class="heading-3 text-ink-900">{s.title}</h3>
							<p class="mt-3 text-ink-800">{s.body}</p>
						</div>
					</div>
				</div>
			{/each}
			<div class="h-16 border-x border-forest-500 lg:h-24"></div>
		</div>
	</section>

	<!-- ============ CTA TENGAH (gelap) ============ -->
	<section class="section-x overflow-hidden bg-ink-900">
		<div
			class="container-site flex flex-col items-start gap-8 py-12 md:flex-row md:items-center md:gap-12 lg:py-14"
		>
			<Asset3D name="orbit" float class="w-40 shrink-0 md:w-52" />
			<p class="heading-3 font-light text-alabaster-200 md:grow">
				Ingin melihat Nuradata 360 bekerja untuk Anda?
			</p>
			<Button variant="light" href="#tantangan">Ayo bicara</Button>
		</div>
	</section>

	<!-- ============ MENGAPA (terang) ============ -->
	<section id="mengapa" class="section-x scroll-mt-20 bg-alabaster-100">
		<div class="container-site py-24 lg:py-[120px]">
			<div class="flex flex-col gap-8 md:flex-row md:items-end md:justify-between">
				<div>
					<p class="eyebrow text-forest-600">Mengapa Nuradata 360?</p>
					<h2 class="heading-1 mt-4 max-w-2xl text-ink-900">
						Keputusan lebih cepat, dengan konteks lengkap.
					</h2>
				</div>
				<Asset3D name="globe" float class="-mb-10 w-48 shrink-0 self-end md:w-64 lg:w-72" />
			</div>
			<div class="mt-16 grid border-t border-forest-500 md:grid-cols-3">
				{#each stats as s, i (s.k)}
					<div
						class="border-b border-forest-500 py-10 md:border-b-0 md:py-12 {i > 0
							? 'md:border-l md:pl-10'
							: 'md:pr-10'}"
					>
						<p class="text-6xl font-extralight text-ink-900 lg:text-7xl">{s.v}</p>
						<p class="eyebrow mt-3 text-forest-600">{s.k}</p>
						<p class="mt-4 text-ink-800">{s.d}</p>
					</div>
				{/each}
			</div>
		</div>
	</section>

	<!-- ============ TANTANGAN / FORM (gelap) ============ -->
	<section id="tantangan" class="section-x scroll-mt-20 bg-ink-900">
		<div class="container-site py-24 lg:py-[120px]">
			<ChallengeForm />
		</div>
	</section>
</main>

<Footer />
