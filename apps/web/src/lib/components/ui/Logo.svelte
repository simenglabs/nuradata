<script lang="ts">
	let { tone = 'light', class: klass = '' }: { tone?: 'light' | 'dark'; class?: string } = $props();
</script>

<!-- Logomark: cincin 360° terbuka + titik "sinyal" — mendengar ke segala arah -->
<span
	class="inline-flex items-center gap-2.5 {tone === 'light'
		? 'text-alabaster-200'
		: 'text-ink-900'} {klass}"
>
	<svg viewBox="0 0 32 32" class="size-7" aria-hidden="true">
		<circle
			cx="16"
			cy="16"
			r="12"
			fill="none"
			stroke="currentColor"
			stroke-width="2"
			stroke-dasharray="62 14"
			stroke-linecap="round"
			transform="rotate(-50 16 16)"
		/>
		<circle
			cx="16"
			cy="16"
			r="5"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			opacity=".55"
		/>
		<circle cx="26.2" cy="7.6" r="2.4" class="fill-lemon-300" />
	</svg>
	<span class="font-label text-[1.375rem] leading-none font-semibold tracking-[0.06em] uppercase">
		Nuradata<span class="font-medium opacity-60">360</span>
	</span>
</span>
