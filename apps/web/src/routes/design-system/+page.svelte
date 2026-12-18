<script lang="ts">
	import { resolve } from '$app/paths';
	import Logo from '#lib/components/ui/Logo.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Asset3D, { type Asset3DName } from '#lib/components/ui/Asset3D.svelte';

	const assets3d: { name: Asset3DName; use: string }[] = [
		{ name: 'orbit', use: 'Motif logo · CTA, register' },
		{ name: 'shield', use: 'Keamanan · login' },
		{ name: 'globe', use: 'Jangkauan · Mengapa' },
		{ name: 'collect', use: 'Langkah 01 · Kumpulkan' },
		{ name: 'understand', use: 'Langkah 02 · Pahami' },
		{ name: 'deliver', use: 'Langkah 03 · Sampaikan' },
		{ name: 'sentiment', use: 'Sentimen · cadangan' }
	];

	type Swatch = { name: string; token: string; hex: string; use: string; dark?: boolean };
	const palette: { group: string; note: string; swatches: Swatch[] }[] = [
		{
			group: 'Ink',
			note: 'Charcoal kebiruan. Latar section gelap, navbar, footer, dan teks utama di latar terang.',
			swatches: [
				{
					name: 'ink-950',
					token: '--color-ink-950',
					hex: '#1a2025',
					use: 'Bayangan, kedalaman',
					dark: true
				},
				{
					name: 'ink-900',
					token: '--color-ink-900',
					hex: '#232b31',
					use: 'Latar gelap utama, tombol dark',
					dark: true
				},
				{
					name: 'ink-800',
					token: '--color-ink-800',
					hex: '#293237',
					use: 'Teks body di latar terang',
					dark: true
				},
				{
					name: 'ink-700',
					token: '--color-ink-700',
					hex: '#3a464d',
					use: 'Hover tombol dark, track',
					dark: true
				},
				{
					name: 'ink-600',
					token: '--color-ink-600',
					hex: '#4d5b63',
					use: 'Ikon nonaktif',
					dark: true
				}
			]
		},
		{
			group: 'Alabaster',
			note: 'Sage pucat yang hangat, bukan putih murni. Latar halaman dan teks di atas latar gelap.',
			swatches: [
				{
					name: 'alabaster-50',
					token: '--color-alabaster-50',
					hex: '#f2f5f0',
					use: 'Permukaan terang'
				},
				{
					name: 'alabaster-100',
					token: '--color-alabaster-100',
					hex: '#e5eae2',
					use: 'Latar halaman (default)'
				},
				{
					name: 'alabaster-200',
					token: '--color-alabaster-200',
					hex: '#dfe5db',
					use: 'Teks/link di latar gelap'
				},
				{
					name: 'alabaster-300',
					token: '--color-alabaster-300',
					hex: '#d2dad0',
					use: 'Section terang alternatif'
				},
				{
					name: 'alabaster-400',
					token: '--color-alabaster-400',
					hex: '#a2afa7',
					use: 'Teks sekunder di latar gelap'
				}
			]
		},
		{
			group: 'Forest',
			note: 'Hijau keabuan. Warna yang paling sering muncul: garis grid 1px (500) serta eyebrow dan link (600 di latar terang, 300 di latar gelap).',
			swatches: [
				{
					name: 'forest-300',
					token: '--color-forest-300',
					hex: '#8fa39b',
					use: 'Eyebrow di latar gelap'
				},
				{ name: 'forest-400', token: '--color-forest-400', hex: '#74887f', use: 'Hover' },
				{
					name: 'forest-500',
					token: '--color-forest-500',
					hex: '#60746d',
					use: 'Garis grid, aksen non-teks',
					dark: true
				},
				{
					name: 'forest-600',
					token: '--color-forest-600',
					hex: '#4e5f59',
					use: 'Eyebrow & link di latar terang',
					dark: true
				},
				{
					name: 'forest-700',
					token: '--color-forest-700',
					hex: '#3d4b46',
					use: 'Latar aksen gelap',
					dark: true
				}
			]
		},
		{
			group: 'Lemon',
			note: 'Highlight neon. Dipakai sangat hemat: titik logo, focus ring, hover navbar, angka penting.',
			swatches: [
				{
					name: 'lemon-300',
					token: '--color-lemon-300',
					hex: '#fffd73',
					use: 'Highlight, focus, selection'
				},
				{
					name: 'lemon-400',
					token: '--color-lemon-400',
					hex: '#f2ef4f',
					use: 'Highlight di latar terang'
				}
			]
		},
		{
			group: 'Sentimen',
			note: 'Ekstensi khusus Nuradata 360 untuk data. Disaturasi agar selaras dengan palet sage.',
			swatches: [
				{ name: 'positive', token: '--color-positive', hex: '#7fb38f', use: 'Sentimen positif' },
				{ name: 'neutral', token: '--color-neutral', hex: '#a2afa7', use: 'Sentimen netral' },
				{ name: 'negative', token: '--color-negative', hex: '#e08a7e', use: 'Sentimen negatif' },
				{
					name: 'warning',
					token: '--color-warning',
					hex: '#ffb266',
					use: 'Status review / peringatan'
				}
			]
		}
	];

	const type = [
		{
			cls: 'heading-display',
			label: 'Display',
			spec: 'Barlow 300 · clamp(40→68px) · lh 1.1',
			sample: 'Dengar semua percakapan.'
		},
		{
			cls: 'heading-1',
			label: 'Heading 1',
			spec: 'Barlow 300 · clamp(32→48px) · lh 1.2',
			sample: 'Dari data, ke model, ke keputusan.'
		},
		{
			cls: 'heading-2',
			label: 'Heading 2',
			spec: 'Barlow 300 · clamp(28→40px) · lh 1.2',
			sample: 'Satu platform untuk semua sumber.'
		},
		{
			cls: 'heading-3',
			label: 'Heading 3',
			spec: 'Barlow 400 · clamp(22→28px) · lh 1.2',
			sample: 'Pengayaan dengan AI'
		},
		{
			cls: 'lead',
			label: 'Lead',
			spec: 'Barlow 300 · 18px · lh 1.55',
			sample: 'Lihat gambaran lengkap reputasi dan isu Anda seketika.'
		},
		{
			cls: 'text-base',
			label: 'Body',
			spec: 'Barlow 400 · 16px · lh 1.5',
			sample: 'Setiap dokumen diberi skor sentimen, entitas, dan tag aset.'
		},
		{
			cls: 'eyebrow',
			label: 'Eyebrow / label',
			spec: 'Rajdhani 600 · 16px · uppercase · ls .06em',
			sample: 'AI untuk media intelligence'
		}
	];

	const principles = [
		[
			'Kontras dua mode',
			'Section bergantian antara charcoal (ink-900) dan sage (alabaster). Tidak ada putih murni sebagai latar.'
		],
		[
			'Garis sebagai struktur',
			'Garis 1px forest-500 membingkai section seperti blueprint: border-x pada container, pembagi antar langkah.'
		],
		[
			'Dua suara tipografi',
			'Barlow tipis untuk narasi yang tenang; Rajdhani uppercase untuk label, navigasi, dan tombol yang teknis.'
		],
		[
			'Aksen yang hemat',
			'Lemon hanya untuk satu titik fokus per layar. Forest untuk semua aksen lain.'
		],
		[
			'Ilustrasi garis',
			'Grafis berupa line-art putih tipis di atas charcoal, bergerak pelan (aliran, sapuan, pemindai).'
		],
		[
			'Ruang lega',
			'Padding vertikal section 120px desktop, padding samping 60px, container 1240px.'
		]
	];
</script>

<svelte:head><title>Design system — Nuradata 360</title></svelte:head>

<div class="min-h-screen bg-alabaster-100">
	<header class="section-x bg-ink-900">
		<div class="container-site flex items-center justify-between py-4">
			<a href={resolve('/')} aria-label="Nuradata 360 — beranda"><Logo /></a>
			<Button variant="nav" href={resolve('/')}>Kembali ke landing</Button>
		</div>
		<div class="container-site rule-forest border-x px-5 pt-16 pb-14 sm:px-8">
			<p class="eyebrow text-forest-300">Nuradata 360 · v1.0</p>
			<h1 class="heading-display mt-4 text-white">Design system</h1>
			<p class="lead mt-5 max-w-2xl text-alabaster-200">
				Token, tipografi, dan komponen untuk semua permukaan Nuradata 360. Semua token tersedia
				sebagai utilitas Tailwind (mis. <code class="font-label text-lemon-300">bg-ink-900</code>,
				<code class="font-label text-lemon-300">text-forest-600</code>) dan CSS variable di
				<code class="font-label text-lemon-300">src/routes/layout.css</code>.
			</p>
		</div>
	</header>

	<main class="section-x">
		<div class="container-site space-y-24 py-20">
			<!-- Prinsip -->
			<section>
				<p class="eyebrow text-forest-600">01 · Prinsip</p>
				<div
					class="rule-forest mt-6 grid gap-px overflow-hidden rounded-md border bg-forest-500/40 sm:grid-cols-2 lg:grid-cols-3"
				>
					{#each principles as [t, d] (t)}
						<div class="bg-alabaster-100 p-6">
							<h3 class="heading-3 text-ink-900">{t}</h3>
							<p class="mt-2 text-ink-800">{d}</p>
						</div>
					{/each}
				</div>
			</section>

			<!-- Warna -->
			<section>
				<p class="eyebrow text-forest-600">02 · Warna</p>
				<h2 class="heading-2 mt-3 text-ink-900">Palet</h2>
				<div class="mt-8 space-y-12">
					{#each palette as g (g.group)}
						<div>
							<div
								class="rule-forest flex flex-col gap-1 border-b pb-3 sm:flex-row sm:items-baseline sm:gap-6"
							>
								<h3 class="font-label text-xl font-semibold tracking-wider text-ink-900 uppercase">
									{g.group}
								</h3>
								<p class="text-ink-800">{g.note}</p>
							</div>
							<div class="mt-5 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5">
								{#each g.swatches as s (s.name)}
									<div class="rule-forest overflow-hidden rounded-md border">
										<div class="flex h-24 items-end p-3" style="background:{s.hex}">
											<span
												class="font-label text-sm font-semibold {s.dark
													? 'text-white'
													: 'text-ink-900'}"
											>
												{s.hex.toUpperCase()}
											</span>
										</div>
										<div class="bg-alabaster-50 p-3">
											<p class="font-label font-semibold text-ink-900">{s.name}</p>
											<p class="text-sm text-ink-600">{s.use}</p>
										</div>
									</div>
								{/each}
							</div>
						</div>
					{/each}
				</div>

				<!-- Proporsi & pasangan -->
				<div class="mt-12 grid gap-6 lg:grid-cols-2">
					<div class="rule-forest rounded-md border p-6">
						<p class="eyebrow text-forest-600">Proporsi pemakaian</p>
						<div class="mt-4 flex h-10 overflow-hidden rounded-sm ring-1 ring-forest-500/50">
							<div class="bg-alabaster-100" style="width:45%"></div>
							<div class="bg-ink-900" style="width:35%"></div>
							<div class="bg-alabaster-300" style="width:12%"></div>
							<div class="bg-forest-500" style="width:6%"></div>
							<div class="bg-lemon-300" style="width:2%"></div>
						</div>
						<p class="mt-3 text-sm text-ink-600">
							Alabaster 45 · Ink 35 · Alabaster-300 12 · Forest 6 · Lemon 2
						</p>
					</div>
					<div class="rule-forest rounded-md border p-6">
						<p class="eyebrow text-forest-600">Pasangan teks yang lolos kontras</p>
						<div class="mt-4 grid grid-cols-2 gap-2 text-sm">
							<div class="rounded-sm bg-ink-900 p-3 text-alabaster-200">
								alabaster-200 / ink-900 · 11.2:1
							</div>
							<div class="rounded-sm bg-ink-900 p-3 text-alabaster-400">
								alabaster-400 / ink-900 · 6.3:1
							</div>
							<div class="rounded-sm bg-alabaster-100 p-3 text-ink-800 ring-1 ring-forest-500/40">
								ink-800 / alabaster-100 · 10.7:1
							</div>
							<div
								class="rounded-sm bg-alabaster-100 p-3 text-forest-600 ring-1 ring-forest-500/40"
							>
								forest-600 / alabaster-100 · 5.5:1
							</div>
						</div>
						<p class="mt-3 text-sm text-ink-600">
							forest-500 di atas alabaster (4.1:1 / 3.5:1) tidak lolos AA untuk teks normal: pakai
							forest-600 untuk semua teks di latar terang, forest-500 hanya untuk garis dan aksen
							non-teks.
						</p>
					</div>
				</div>
			</section>

			<!-- Tipografi -->
			<section>
				<p class="eyebrow text-forest-600">03 · Tipografi</p>
				<h2 class="heading-2 mt-3 text-ink-900">Barlow & Rajdhani</h2>
				<div class="mt-8 grid gap-6 md:grid-cols-2">
					<div class="rounded-md bg-ink-900 p-8 text-alabaster-200">
						<p class="eyebrow text-forest-300">Narasi · Barlow</p>
						<p class="mt-4 text-7xl font-extralight text-white">Aa</p>
						<p class="mt-4 text-alabaster-400">
							200 · 300 · 400 · 500 · 600 — judul tipis (300), body 400.
						</p>
					</div>
					<div class="rounded-md bg-ink-900 p-8 text-alabaster-200">
						<p class="eyebrow text-forest-300">Teknis · Rajdhani</p>
						<p class="mt-4 font-label text-7xl font-semibold text-white">AA</p>
						<p class="mt-4 text-alabaster-400">
							500 · 600 · 700 — selalu uppercase: label, nav, tombol, angka kode.
						</p>
					</div>
				</div>
				<div class="rule-forest mt-8 border-t">
					{#each type as t (t.label)}
						<div
							class="rule-forest grid gap-2 border-b py-6 md:grid-cols-[220px_1fr] md:items-baseline"
						>
							<div>
								<p class="font-label font-semibold text-ink-900 uppercase">{t.label}</p>
								<p class="text-sm text-ink-600">{t.spec}</p>
								<code class="text-sm text-forest-600">.{t.cls}</code>
							</div>
							<p class="{t.cls} text-ink-900">{t.sample}</p>
						</div>
					{/each}
				</div>
			</section>

			<!-- Tombol -->
			<section>
				<p class="eyebrow text-forest-600">04 · Tombol</p>
				<h2 class="heading-2 mt-3 text-ink-900">Button</h2>
				<p class="mt-3 max-w-2xl text-ink-800">
					Rajdhani 600 uppercase, radius 4px, padding asimetris <code>12 14 12 28</code> dengan
					chevron yang bergeser saat hover. Komponen:
					<code class="text-forest-600">$lib/components/ui/Button.svelte</code>.
				</p>
				<div class="mt-8 grid gap-6 md:grid-cols-2">
					<div
						class="rule-forest flex flex-wrap items-center gap-4 rounded-md border bg-alabaster-100 p-8"
					>
						<Button variant="dark">Primary dark</Button>
						<Button variant="ghost">Ghost</Button>
						<Button variant="link">Link</Button>
					</div>
					<div class="flex flex-wrap items-center gap-4 rounded-md bg-ink-900 p-8">
						<Button variant="light">Primary light</Button>
						<Button variant="ghost-light">Ghost</Button>
						<Button variant="link-light">Link</Button>
						<Button variant="nav">Nav CTA</Button>
					</div>
				</div>
			</section>

			<!-- Form -->
			<section>
				<p class="eyebrow text-forest-600">05 · Form</p>
				<h2 class="heading-2 mt-3 text-ink-900">Input</h2>
				<div class="mt-8 grid gap-6 md:grid-cols-2">
					<div class="rule-forest grid gap-4 rounded-md border bg-alabaster-100 p-8">
						<label class="grid gap-2">
							<span class="eyebrow text-sm text-forest-600">Label</span>
							<input
								class="rounded-sm border border-forest-500/60 bg-alabaster-50 px-4 py-3 text-ink-900 placeholder:text-ink-600/60 focus:border-ink-900 focus:outline-none"
								placeholder="Placeholder"
							/>
						</label>
					</div>
					<div class="grid gap-4 rounded-md bg-ink-900 p-8">
						<label class="grid gap-2">
							<span class="eyebrow text-sm text-alabaster-400">Label</span>
							<input
								class="rounded-sm border border-forest-500/60 bg-transparent px-4 py-3 text-alabaster-200 placeholder:text-alabaster-400/70 focus:border-lemon-300 focus:outline-none"
								placeholder="Placeholder"
							/>
						</label>
					</div>
				</div>
			</section>

			<!-- Pola -->
			<section>
				<p class="eyebrow text-forest-600">06 · Pola</p>
				<h2 class="heading-2 mt-3 text-ink-900">Grid blueprint, kartu, dan statistik</h2>
				<div class="mt-8 grid gap-6 lg:grid-cols-3">
					<div class="lg:col-span-2">
						<div class="border-x border-t border-forest-500 bg-alabaster-300 p-6">
							<p class="eyebrow text-forest-600">Langkah berbingkai</p>
						</div>
						{#each ['Kumpulkan', 'Pahami'] as k, i (k)}
							<div class="flex border border-forest-500 bg-alabaster-300 {i ? 'border-t-0' : ''}">
								<div class="w-1/4 p-6">
									<p class="dots font-label text-sm text-forest-600 uppercase">Mengalir</p>
								</div>
								<div class="w-3/4 border-l border-forest-500 p-6">
									<p
										class="font-label text-2xl font-semibold tracking-[0.08em] text-ink-900 uppercase"
									>
										{k}
									</p>
								</div>
							</div>
						{/each}
					</div>
					<div class="space-y-6">
						<div class="rule-forest rounded-md border p-6">
							<p class="text-6xl font-extralight text-ink-900">+533 rb</p>
							<p class="eyebrow mt-2 text-forest-600">Statistik</p>
						</div>
						<div class="rule-forest rounded-md border p-6">
							<p class="eyebrow text-forest-600">Chip sentimen</p>
							<div class="mt-3 flex flex-wrap gap-2">
								{#each [['Positif', 'bg-positive'], ['Netral', 'bg-neutral'], ['Negatif', 'bg-negative'], ['Review', 'bg-warning']] as [l, c] (l)}
									<span
										class="inline-flex items-center gap-2 rounded-full border border-forest-500/50 px-3 py-1 font-label text-sm font-semibold text-ink-900 uppercase"
									>
										<span class="size-2 rounded-full {c}"></span>{l}
									</span>
								{/each}
							</div>
						</div>
					</div>
				</div>
			</section>

			<!-- Token lain -->
			<section>
				<p class="eyebrow text-forest-600">07 · Ilustrasi 3D</p>
				<h2 class="heading-2 mt-3 text-ink-900">Asset 3D</h2>
				<p class="mt-3 max-w-2xl text-ink-800">
					Render Three.js berlatar transparan (WebP + PNG, 1200px) di <code class="text-forest-600">
						static/3d/
					</code>. Pakai komponen <code class="text-forest-600">Asset3D</code>; render ulang dengan
					<code class="text-forest-600">pnpm assets:3d</code>.
				</p>
				<div class="mt-8 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
					{#each assets3d as a, i (a.name)}
						<div class="rule-forest overflow-hidden rounded-md border">
							<div class="{i % 2 ? 'bg-alabaster-300' : 'bg-ink-900'} p-4">
								<Asset3D name={a.name} />
							</div>
							<div class="bg-alabaster-50 p-3">
								<p class="font-label font-semibold text-ink-900">{a.name}</p>
								<p class="text-sm text-ink-600">{a.use}</p>
							</div>
						</div>
					{/each}
				</div>
			</section>

			<section>
				<p class="eyebrow text-forest-600">08 · Token lain</p>
				<div class="rule-forest mt-6 overflow-x-auto rounded-md border">
					<table class="w-full text-left text-sm">
						<thead class="bg-ink-900 font-label tracking-wider text-alabaster-200 uppercase">
							<tr>
								<th class="p-3">Token</th><th class="p-3">Nilai</th><th class="p-3">Pemakaian</th>
							</tr>
						</thead>
						<tbody class="divide-y divide-forest-500/40 bg-alabaster-50">
							{#each [['--radius-xs', '3px', 'Tombol navbar'], ['--radius-sm', '4px', 'Tombol, input'], ['--radius-md', '8px', 'Kartu, panel'], ['--radius-lg', '12px', 'Modal'], ['--container-site', '1240px', 'Lebar konten maksimum'], ['.section-x', '20 / 40 / 60px', 'Padding samping mobile / tablet / desktop'], ['Section Y', '96px / 120px', 'Padding vertikal mobile / desktop'], ['--ease-brand', 'cubic-bezier(.63,0,.325,.995)', 'Semua animasi'], ['Breakpoint', '480 · 768 · 992 · 1280 · 1440', 'Mengikuti referensi']] as [t, v, u] (t)}
								<tr>
									<td class="p-3 font-mono text-forest-600">{t}</td><td class="p-3 text-ink-900">
										{v}
									</td><td class="p-3 text-ink-800">{u}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
		</div>
	</main>
</div>
