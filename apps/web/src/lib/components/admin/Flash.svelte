<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import CircleX from '@lucide/svelte/icons/circle-x';
	import KeyRound from '@lucide/svelte/icons/key-round';

	type Result = { ok?: boolean; message?: string; secret?: { email: string; password: string } };
	let { result }: { result: Result | null | undefined } = $props();
	let copied = $state(false);

	async function copy(text: string) {
		await navigator.clipboard.writeText(text);
		copied = true;
		setTimeout(() => (copied = false), 1500);
	}
</script>

<div role="status" aria-live="polite">
	{#if result?.message}
		<p
			class="nd-panel mb-5 flex items-center gap-2.5 px-4 py-3 text-[13.5px] {result.ok
				? 'border-pos/50'
				: 'border-neg/50'}"
		>
			{#if result.ok}
				<Check size={16} strokeWidth={2} class="shrink-0 text-pos" aria-hidden="true" />
			{:else}
				<CircleX size={16} strokeWidth={2} class="shrink-0 text-neg" aria-hidden="true" />
			{/if}
			<span>
				<span class="sr-only">{result.ok ? 'Berhasil:' : 'Gagal:'}</span>
				{result.message}
			</span>
		</p>
	{/if}
	{#if result?.secret}
		<div class="nd-panel mb-5 border-warn/60 px-4 py-4 text-[13.5px]">
			<p class="flex items-center gap-2 font-semibold">
				<KeyRound size={16} strokeWidth={1.75} class="text-warn" aria-hidden="true" />
				Password sementara — hanya ditampilkan sekali
			</p>
			<p class="mt-2 text-muted">{result.secret.email}</p>
			<div class="mt-2 flex flex-wrap items-center gap-2">
				<code class="rounded-[10px] bg-raised px-3 py-2 font-mono text-[15px] select-all">
					{result.secret.password}
				</code>
				<button
					type="button"
					class="nd-btn nd-btn-secondary"
					onclick={() => copy(result.secret!.password)}
				>
					{copied ? 'Tersalin' : 'Salin'}
				</button>
			</div>
			<p class="mt-2 text-muted">
				Bagikan lewat jalur aman dan minta pengguna segera menggantinya.
			</p>
		</div>
	{/if}
</div>
