<script lang="ts">
	// Asset 3D statis (render Three.js, latar transparan) dari static/3d/.
	// Generator: scripts/3d/render.mjs
	export type Asset3DName =
		'orbit' | 'collect' | 'understand' | 'deliver' | 'sentiment' | 'shield' | 'globe';

	let {
		name,
		alt = '',
		float = false,
		eager = false,
		class: klass = ''
	}: {
		name: Asset3DName;
		/** Kosongkan untuk ilustrasi dekoratif */
		alt?: string;
		/** Animasi melayang pelan */
		float?: boolean;
		/** Muat langsung (untuk asset di atas lipatan) */
		eager?: boolean;
		class?: string;
	} = $props();
</script>

<picture class="block {klass}">
	<source srcset="/3d/{name}.webp" type="image/webp" />
	<img
		src="/3d/{name}.png"
		{alt}
		aria-hidden={alt ? undefined : 'true'}
		width="1200"
		height="1200"
		loading={eager ? 'eager' : 'lazy'}
		decoding="async"
		class="h-auto w-full select-none {float ? 'animate-float' : ''}"
		draggable="false"
	/>
</picture>
