/**
 * Pengurai Markdown minimal untuk teks analisis AI: judul (##), poin (- / * / 1.),
 * paragraf, dan **tebal**. Hasilnya struktur data yang dirender komponen Svelte
 * (tanpa {@html}), jadi keluaran model tidak bisa menyisipkan HTML/skrip.
 */
export type Inline = { text: string; bold: boolean };
export type Block =
	{ kind: 'h'; text: Inline[] } | { kind: 'p'; text: Inline[] } | { kind: 'ul'; items: Inline[][] };

export function inline(s: string): Inline[] {
	const out: Inline[] = [];
	const parts = s.split(/(\*\*[^*]+\*\*)/g);
	for (const part of parts) {
		if (!part) continue;
		const bold = part.startsWith('**') && part.endsWith('**') && part.length > 4;
		// Sisa penanda Markdown lain (*miring*, `kode`) dibuang agar teks bersih.
		const text = (bold ? part.slice(2, -2) : part).replace(
			/`|(?<!\w)\*(?!\s)|(?<!\s)\*(?!\w)/g,
			''
		);
		if (text) out.push({ text, bold });
	}
	return out;
}

export function parseInsight(md: string): Block[] {
	const blocks: Block[] = [];
	let para: string[] = [];
	const flush = () => {
		if (para.length) blocks.push({ kind: 'p', text: inline(para.join(' ')) });
		para = [];
	};
	for (const raw of md.replace(/\r/g, '').split('\n')) {
		const line = raw.trim();
		if (!line) {
			flush();
			continue;
		}
		const h = /^#{1,6}\s+(.*)$/.exec(line);
		if (h) {
			flush();
			blocks.push({ kind: 'h', text: inline(h[1].replace(/:$/, '')) });
			continue;
		}
		const li = /^(?:[-*•]|\d+[.)])\s+(.*)$/.exec(line);
		if (li) {
			flush();
			const last = blocks.at(-1);
			if (last?.kind === 'ul') last.items.push(inline(li[1]));
			else blocks.push({ kind: 'ul', items: [inline(li[1])] });
			continue;
		}
		para.push(line);
	}
	flush();
	return blocks;
}
