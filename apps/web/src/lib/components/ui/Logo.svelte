<script lang="ts">
	let {
		tone = 'light',
		class: klass = ''
	}: { tone?: 'light' | 'dark' | 'workspace'; class?: string } = $props();
</script>

<!-- Logomark: cincin 360° terbuka + titik "sinyal" — mendengar ke segala arah -->
<span
	class="inline-flex items-center gap-2.5 {tone === 'workspace'
		? 'text-fg'
		: tone === 'light'
			? 'text-alabaster-200'
			: 'text-ink-900'} {klass}"
>
	<span
		class="grid shrink-0 place-items-center {tone === 'workspace'
			? 'size-9 rounded-[11px] bg-primary text-on-primary shadow-sm'
			: 'size-7'}"
	>
		<svg viewBox="0 0 32 32" class={tone === 'workspace' ? 'size-6' : 'size-7'} aria-hidden="true">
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
			<circle
				cx="26.2"
				cy="7.6"
				r="2.4"
				class={tone === 'workspace' ? 'fill-current' : 'fill-lemon-300'}
			/>
		</svg>
	</span>
	<span
		class={tone === 'workspace'
			? 'text-[15px] leading-none font-bold tracking-[0.02em] uppercase'
			: 'font-label text-[1.375rem] leading-none font-semibold tracking-[0.06em] uppercase'}
	>
		Nuradata<span
			class={tone === 'workspace' ? 'ml-1 font-medium text-muted' : 'font-medium opacity-60'}
		>
			360
		</span>
	</span>
</span>
