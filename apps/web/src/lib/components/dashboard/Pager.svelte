<script lang="ts">
	import ChevronLeft from '@lucide/svelte/icons/chevron-left';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import { Button } from '#lib/components/glass/index.js';
	import { nf } from './format.js';
	import { withParams } from './url.svelte.js';

	let { total, page, size, label }: { total: number; page: number; size: number; label: string } =
		$props();
	// ES membatasi jendela paginasi 10.000 dokumen.
	const pages = $derived(Math.min(Math.ceil(total / size), Math.floor(10000 / size)));
</script>

{#if pages > 1}
	<nav
		class="mt-4 flex items-center justify-between gap-3 border-t border-line pt-4 text-[13px]"
		aria-label="Halaman {label}"
	>
		<span class="text-muted tabular-nums">Halaman {nf.format(page)} dari {nf.format(pages)}</span>
		<div class="flex gap-2">
			{#if page > 1}
				<Button href={withParams({ page: page - 1 })} icon={ChevronLeft} data-sveltekit-noscroll>
					Sebelumnya
				</Button>
			{/if}
			{#if page < pages}
				<Button
					href={withParams({ page: page + 1 })}
					iconRight={ChevronRight}
					data-sveltekit-noscroll
				>
					Berikutnya
				</Button>
			{/if}
		</div>
	</nav>
{/if}
