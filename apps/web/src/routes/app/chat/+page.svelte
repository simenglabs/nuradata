<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { resolve } from '$app/paths';
	import Bot from '@lucide/svelte/icons/bot';
	import SendHorizontal from '@lucide/svelte/icons/send-horizontal';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import Trash2 from '@lucide/svelte/icons/trash-2';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import PageHead from '#lib/components/dashboard/PageHead.svelte';
	import { Button, Glass } from '#lib/components/glass/index.js';
	import ChatBlocks from '#lib/components/chat/ChatBlocks.svelte';
	import Markdown from '#lib/components/chat/Markdown.svelte';
	import type { ChatReply } from '#lib/components/chat/types.js';

	type Turn = { id: number; q: string; reply: ChatReply | null };

	const STORE = 'nd-chat-v1';
	const SUGGESTIONS = [
		'Bagaimana tren berita banjir seminggu terakhir?',
		'Siapa tokoh yang paling banyak dibahas bulan ini?',
		'Bandingkan BBRI, BMRI, dan BBCA',
		'Saham bank dengan dividen tinggi dan PER di bawah 10',
		'Emiten apa yang paling diberitakan minggu ini dan sentimennya?',
		'Apa yang ramai di media sosial soal BBM 2 minggu terakhir?'
	];

	let turns = $state<Turn[]>([]);
	let input = $state('');
	let busy = $state(false);
	let inputEl = $state<HTMLTextAreaElement>();
	let endEl = $state<HTMLDivElement>();

	onMount(() => {
		try {
			const saved = JSON.parse(sessionStorage.getItem(STORE) ?? '[]') as Turn[];
			turns = saved.filter((t) => t.reply);
		} catch {
			/* abaikan riwayat rusak */
		}
	});
	function persist() {
		try {
			// Simpan 10 percakapan terakhir saja (hasil berisi tabel/grafik).
			sessionStorage.setItem(STORE, JSON.stringify(turns.filter((t) => t.reply).slice(-10)));
		} catch {
			/* kuota penuh: abaikan */
		}
	}

	/** Konteks ringkas untuk pertanyaan lanjutan ("bagaimana dengan BMRI?"). */
	function context(): string {
		const last = turns.filter((t) => t.reply?.status === 'ok').at(-1);
		if (!last) return '';
		// Ringkas (hemat token): cukup pertanyaan + awal jawaban untuk memahami rujukan.
		return `${last.q} → ${(last.reply?.answer ?? '').slice(0, 160)}`.slice(0, 300);
	}

	async function ask(q: string) {
		q = q.trim();
		if (!q || busy) return;
		const ctx = context();
		const turn: Turn = { id: Date.now(), q, reply: null };
		turns.push(turn);
		input = '';
		busy = true;
		await tick();
		endEl?.scrollIntoView({ behavior: 'smooth', block: 'end' });
		let reply: ChatReply;
		try {
			const res = await fetch(resolve('/app/chat/ask'), {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ q, context: ctx })
			});
			reply = res.ok
				? ((await res.json()) as ChatReply)
				: { status: 'failed', message: 'Pertanyaan tidak dapat diproses.' };
		} catch {
			reply = { status: 'failed', message: 'Asisten tidak dapat dihubungi.' };
		}
		const i = turns.findIndex((t) => t.id === turn.id);
		if (i >= 0) turns[i].reply = reply;
		busy = false;
		persist();
		await tick();
		inputEl?.focus();
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
			e.preventDefault();
			void ask(input);
		}
	}
	function clear() {
		turns = [];
		persist();
		inputEl?.focus();
	}
	const modelName = (m: string | null | undefined) => (m ?? '').replace(/:free$/, '');
	const nf = new Intl.NumberFormat('id-ID');
	const tokens = (u: { prompt: number; completion: number }) =>
		u.prompt + u.completion
			? `${nf.format(u.prompt + u.completion)} token`
			: 'Tanpa token AI (jawaban tersimpan/sapaan)';
</script>

<PageHead
	title="Asisten AI"
	eyebrow="Dashboard"
	lead="Tanya dengan bahasa sehari-hari tentang berita, media sosial, tokoh, dan saham. Jawaban disusun dari data Nuradata, lengkap dengan grafik dan tabel."
>
	{#snippet actions()}
		{#if turns.length}
			<Button variant="ghost" size="sm" icon={Trash2} onclick={clear} disabled={busy}>
				Hapus percakapan
			</Button>
		{/if}
	{/snippet}
</PageHead>

<div class="mx-auto mt-6 max-w-5xl">
	{#if !turns.length}
		<Glass material="thick" class="nd-rise rounded-[22px] p-6 text-center">
			<Bot size={32} class="mx-auto text-primary" aria-hidden="true" />
			<h2 class="mt-3 text-[17px] font-semibold">Mulai dengan salah satu contoh</h2>
			<p class="mt-1 text-[13px] text-muted">
				Atau ketik pertanyaan sendiri di bawah. Rentang bawaan 30 hari bila tidak disebutkan.
			</p>
			<div class="mt-5 flex flex-wrap justify-center gap-2">
				{#each SUGGESTIONS as s (s)}
					<button
						type="button"
						class="rounded-full border border-line bg-raised px-3.5 py-1.5 text-[13px] transition-colors hover:border-primary/50 hover:text-primary"
						onclick={() => void ask(s)}
					>
						{s}
					</button>
				{/each}
			</div>
		</Glass>
	{/if}

	<ol class="space-y-6" aria-live="polite">
		{#each turns as t (t.id)}
			<li class="space-y-3">
				<div class="flex justify-end">
					<p
						class="max-w-[80%] rounded-[18px] rounded-br-[6px] bg-primary px-4 py-2.5 text-[14px] text-on-primary"
					>
						{t.q}
					</p>
				</div>
				<Glass as="article" material="thick" class="nd-rise rounded-[22px] p-5">
					{#if !t.reply}
						<div role="status" class="flex items-center gap-2 text-[13px] text-muted">
							<Sparkles size={16} class="animate-pulse text-primary" aria-hidden="true" />
							Mencari data dan menyusun analisis… (biasanya 5–20 detik)
						</div>
						<div class="mt-4 space-y-2" aria-hidden="true">
							{#each [90, 100, 76] as w, i (i)}
								<div class="h-3 animate-pulse rounded-full bg-raised" style="width: {w}%"></div>
							{/each}
						</div>
					{:else}
						{@const r = t.reply}
						{#if r.status === 'failed' || r.status === 'disabled' || r.message}
							<p
								class="mb-4 flex items-start gap-2 rounded-[12px] border border-line bg-raised px-3 py-2 text-[12.5px]"
								role="status"
							>
								<TriangleAlert size={15} class="mt-px shrink-0 text-neg" aria-hidden="true" />
								<span>{r.message ?? 'Terjadi kesalahan.'}</span>
							</p>
						{/if}
						{#if r.answer}
							<div class="flex gap-3">
								<Bot size={20} class="mt-0.5 shrink-0 text-primary" aria-hidden="true" />
								<div class="min-w-0 flex-1"><Markdown content={r.answer} /></div>
							</div>
						{/if}
						{#if r.blocks?.length}
							<div class="mt-5"><ChatBlocks blocks={r.blocks} /></div>
						{/if}
						{#if r.status === 'ok' || r.status === 'partial'}
							<p class="mt-4 border-t border-line pt-3 text-[11.5px] text-muted">
								{#if r.model}Ditulis AI ({modelName(r.model)}).{/if}
								{#if r.usage}{tokens(r.usage)}.{/if}
								{r.visual_source === 'ai'
									? 'Jenis grafik dipilih AI sesuai pertanyaan'
									: 'Jenis grafik dipilih otomatis dari bentuk data'}; angkanya diambil langsung
								dari data. Teks analisis bisa keliru. Bukan rekomendasi investasi.
							</p>
						{/if}
					{/if}
				</Glass>
			</li>
		{/each}
	</ol>
	<div bind:this={endEl} class="scroll-mb-32"></div>

	<!-- Kotak tanya menempel di bawah kolom konten (tidak menutupi sidebar) -->
	<form
		class="sticky bottom-0 z-20 mt-6 pb-4"
		onsubmit={(e) => {
			e.preventDefault();
			void ask(input);
		}}
	>
		<Glass material="thick" class="flex items-end gap-2 rounded-[20px] p-2 shadow-lg">
			<label for="chat-q" class="sr-only">Pertanyaan</label>
			<textarea
				id="chat-q"
				bind:this={inputEl}
				bind:value={input}
				onkeydown={onKey}
				rows="1"
				maxlength="500"
				placeholder="Tanya tentang berita, tokoh, media sosial, atau saham…"
				class="field-sizing-content max-h-40 min-h-10 flex-1 resize-none bg-transparent px-3 py-2 text-[14px] placeholder:text-muted focus:outline-none"
			></textarea>
			<Button
				type="submit"
				variant="primary"
				size="icon"
				icon={SendHorizontal}
				disabled={busy || !input.trim()}
				aria-label="Kirim pertanyaan"
			/>
		</Glass>
		<p class="mt-1.5 text-center text-[11px] text-muted">
			Enter untuk kirim · Shift+Enter baris baru · maks. 6 pertanyaan/menit
		</p>
	</form>
</div>
