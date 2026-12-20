<script lang="ts">
	import X from '@lucide/svelte/icons/x';

	let { label, href }: { label: string; href: string } = $props();
</script>

<!-- eslint-disable svelte/no-navigation-without-resolve -- href dibangun pemanggil (query string) -->
<a
	{href}
	aria-label="Hapus filter {label}"
	class="nd-pop group inline-flex h-8 max-w-[min(100%,18rem)] items-center gap-1.5 rounded-full border border-line bg-raised pr-1.5 pl-3 text-[12.5px] font-medium shadow-[inset_0_1px_0_var(--g-edge)] backdrop-blur-xl transition-colors duration-200 hover:border-control"
>
	<span class="truncate">{label}</span>
	<span
		class="grid size-5 shrink-0 place-items-center rounded-full text-muted transition-colors group-hover:bg-neg/15 group-hover:text-neg"
		aria-hidden="true"
	>
		<X size={12} strokeWidth={2.25} />
	</span>
</a>
<!-- eslint-enable svelte/no-navigation-without-resolve -->
