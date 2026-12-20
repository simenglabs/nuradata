<script lang="ts">
	import { resolve } from '$app/paths';
	import Button from '../glass/Button.svelte';
	import Logo from '../ui/Logo.svelte';

	const home = resolve('/');
	const cols = [
		{
			title: 'Produk',
			items: [
				['Platform', `${home}#platform`],
				['Telusuri sumber', `${home}#mengapa`],
				['Cara kerja', `${home}#cara-kerja`]
			]
		},
		{ title: 'Perusahaan', items: [['Kontak', `${home}#tantangan`]] },
		{ title: 'Sumber daya', items: [['Design system', resolve('/design-system')]] }
	];
</script>

<footer class="mx-auto w-full max-w-[1280px] px-4 pt-8 pb-5 sm:px-6 lg:px-8">
	<div class="rounded-[22px] border border-line bg-surface">
		<div class="grid gap-8 p-6 sm:p-8 md:grid-cols-[minmax(0,1fr)_1.4fr] md:gap-12">
			<div class="max-w-sm">
				<a href={home} aria-label="Nuradata 360 — beranda" class="inline-flex rounded-[11px]">
					<Logo tone="workspace" />
				</a>
				<p class="mt-4 leading-relaxed text-muted">
					Pantau berita daring dan percakapan sosial, lalu gunakan sinyal sentimen, entitas, dan
					aset untuk mengambil keputusan.
				</p>
				<Button href="{home}#tantangan" class="mt-5">Minta demo</Button>
			</div>
			<div class="grid grid-cols-2 gap-5 sm:grid-cols-3">
				{#each cols as col (col.title)}
					<div>
						<p class="font-semibold">{col.title}</p>
						<ul class="mt-3 space-y-2.5">
							{#each col.items as [label, href] (label)}
								<li>
									<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- href sudah di-resolve di script -->
									<a {href} class="text-muted hover:text-primary">{label}</a>
								</li>
							{/each}
						</ul>
					</div>
				{/each}
			</div>
		</div>
		<div class="border-t border-line px-6 py-4 text-xs text-muted sm:px-8">
			© {new Date().getFullYear()} Nuradata 360. Hak cipta dilindungi.
		</div>
	</div>
</footer>
