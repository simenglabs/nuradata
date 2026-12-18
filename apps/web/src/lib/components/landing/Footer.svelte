<script lang="ts">
	import { resolve } from '$app/paths';
	import Logo from '../ui/Logo.svelte';
	import Button from '../ui/Button.svelte';

	const home = resolve('/');
	const cols = [
		{
			title: 'Produk',
			items: [
				['Platform', `${home}#platform`],
				['Cara kerja', `${home}#cara-kerja`],
				['Mengapa Nuradata', `${home}#mengapa`]
			]
		},
		{ title: 'Perusahaan', items: [['Kontak', `${home}#tantangan`]] },
		{ title: 'Sumber daya', items: [['Design system', resolve('/design-system')]] }
	];
</script>

<footer class="section-x bg-ink-900 text-alabaster-200">
	<div
		class="container-site rule-forest grid gap-12 border-x py-20 md:grid-cols-[1.4fr_2fr] md:px-8"
	>
		<div class="max-w-sm">
			<Logo />
			<p class="mt-6 text-alabaster-400">
				Nuradata 360 adalah platform media & social intelligence: memantau berita daring dan
				percakapan sosial, lalu mengubahnya menjadi sinyal sentimen, entitas, dan aset yang siap
				dipakai untuk keputusan.
			</p>
			<Button variant="nav" href="{home}#tantangan" class="mt-8">Minta demo</Button>
		</div>
		<div class="grid grid-cols-2 gap-10 sm:grid-cols-3">
			{#each cols as c (c.title)}
				<div>
					<p class="eyebrow text-forest-300">{c.title}</p>
					<ul class="mt-5 space-y-3">
						{#each c.items as [it, href] (it)}
							<li>
								<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href sudah di-resolve() di <script> -->
								<a {href} class="text-alabaster-200 transition-colors hover:text-lemon-300">
									{it}
								</a>
							</li>
						{/each}
					</ul>
				</div>
			{/each}
		</div>
	</div>
	<div
		class="container-site rule-forest flex flex-col gap-3 border-x border-t py-6 text-sm text-alabaster-400 sm:flex-row sm:justify-between md:px-8"
	>
		<p>© {new Date().getFullYear()} Nuradata 360. Hak cipta dilindungi.</p>
		<p>Media & social intelligence berbasis AI.</p>
	</div>
</footer>
