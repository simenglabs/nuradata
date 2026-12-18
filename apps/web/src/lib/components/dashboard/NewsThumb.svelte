<script lang="ts">
	import { resolve } from '$app/paths';

	let { id }: { id: string } = $props();
	let failed = $state(false);
	let loaded = $state(false);

	/**
	 * Pasang listener lewat attachment, bukan atribut onload/onerror: SSR Svelte
	 * menyisipkan handler inline untuk atribut itu, dan CSP kita memblokir skrip inline.
	 * Gambar yang selesai sebelum hydration dicek lewat `complete`.
	 */
	function track(img: HTMLImageElement) {
		const done = () => {
			if (img.naturalWidth > 0) loaded = true;
			else failed = true;
		};
		if (img.complete) done();
		img.addEventListener('load', done);
		img.addEventListener('error', done);
		return () => {
			img.removeEventListener('load', done);
			img.removeEventListener('error', done);
		};
	}
</script>

<!-- Gambar lewat proxy backend; bila tidak ada, kotak tetap tampil sebagai placeholder. -->
<div
	class="relative aspect-[4/3] w-24 shrink-0 overflow-hidden rounded-[14px] border border-line bg-raised shadow-[inset_0_1px_0_var(--g-edge)] sm:w-36"
>
	{#if !failed}
		<img
			src={resolve('/app/news/image/[id]', { id })}
			alt=""
			loading="lazy"
			decoding="async"
			referrerpolicy="no-referrer"
			class="size-full object-cover transition-[opacity,transform] duration-500 ease-[var(--nd-ease)] {loaded
				? 'scale-100 opacity-100'
				: 'opacity-0'}"
			{@attach track}
		/>
	{/if}
	{#if failed || !loaded}
		<svg
			class="absolute inset-0 m-auto size-6 text-nodata"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			aria-hidden="true"
		>
			<rect x="3" y="5" width="18" height="14" rx="2" /><circle cx="9" cy="10" r="1.5" /><path
				d="m21 16-5-5-8 8"
			/>
		</svg>
	{/if}
</div>
