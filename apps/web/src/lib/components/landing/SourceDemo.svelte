<script lang="ts">
	import ArrowDownRight from '@lucide/svelte/icons/arrow-down-right';
	import FileText from '@lucide/svelte/icons/file-text';
	import MessagesSquare from '@lucide/svelte/icons/messages-square';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import { issue, peak, regions, sources } from './story-data.js';

	const questions = [
		{
			label: 'Apa yang terjadi pada 16 Mei?',
			answer: `Volume mencapai ${peak.news + peak.social} sebutan pada 16 Mei, terdiri dari ${peak.news} artikel dan ${peak.social} unggahan. Berita melaporkan penyesuaian jadwal pada pagi hari. Penumpang kemudian membahas antrean di titik transit.`,
			references: sources
		},
		{
			label: 'Di mana isu paling sering disebut?',
			answer: `${regions[0].name} paling sering disebut (${regions[0].count}), disusul ${regions[1].name} (${regions[1].count}). Dokumen yang menyebut keduanya membahas perubahan perjalanan menuju Jakarta dan titik transit di Bekasi.`,
			references: [sources[0]]
		}
	] as const;

	let selected = $state(0);
	let openSource = $state(sources[0].id);
	const current = $derived(questions[selected]);

	function choose(index: number) {
		selected = index;
		openSource = questions[index].references[0].id;
	}
</script>

<div class="demo-grid">
	<div class="query">
		<div class="panel-head">
			<span><Sparkles size={19} aria-hidden="true" /> Tanya Nuradata</span>
			<small>Contoh interaktif</small>
		</div>
		<div class="questions" role="group" aria-label="Pertanyaan contoh">
			{#each questions as question, index (question.label)}
				<button type="button" aria-pressed={selected === index} onclick={() => choose(index)}>
					{question.label}
					<ArrowDownRight size={15} aria-hidden="true" />
				</button>
			{/each}
		</div>
		<div class="answer" aria-live="polite">
			{#key selected}
				<p>{current.answer}</p>
			{/key}
		</div>
		<div class="references" role="group" aria-label="Rujukan jawaban">
			{#each current.references as source (source.id)}
				<button
					type="button"
					aria-controls="detail-{source.id}"
					aria-pressed={openSource === source.id}
					onclick={() => (openSource = source.id)}
				>
					<FileText size={14} aria-hidden="true" />
					{source.id}
				</button>
			{/each}
		</div>
	</div>

	<div class="documents">
		<div class="panel-head">
			<span><MessagesSquare size={19} aria-hidden="true" /> Dokumen sumber</span>
			<small>{issue}</small>
		</div>
		{#each sources as source (source.id)}
			<div class="document">
				<button
					type="button"
					class="document-toggle"
					id="toggle-{source.id}"
					aria-expanded={openSource === source.id}
					aria-controls="detail-{source.id}"
					onclick={() => (openSource = openSource === source.id ? '' : source.id)}
				>
					<span>
						<small>{source.id} · {source.channel}</small>
						<strong>{source.title}</strong>
					</span>
					<ArrowDownRight size={17} aria-hidden="true" />
				</button>
				<div
					id="detail-{source.id}"
					aria-labelledby="toggle-{source.id}"
					hidden={openSource !== source.id}
					class="document-detail"
				>
					<p>{source.excerpt}</p>
					<p class="metadata">{source.date} · {source.region}</p>
				</div>
			</div>
		{/each}
	</div>
</div>

<style>
	.demo-grid {
		display: grid;
		gap: 0.8rem;
	}
	.query,
	.documents {
		min-width: 0;
		border: 1px solid #91a1ea43;
		border-radius: 0.9rem;
		background: #111932;
	}
	.panel-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding: 0.9rem 1rem;
		border-bottom: 1px solid #91a1ea35;
	}
	.panel-head span {
		display: inline-flex;
		align-items: center;
		gap: 0.55rem;
		font-weight: 650;
	}
	small {
		color: #b7c1dc;
		font-size: 0.71rem;
	}
	.questions {
		display: grid;
		gap: 0.45rem;
		padding: 1rem 1rem 0;
	}
	.questions button,
	.references button {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.4rem;
		min-height: 2.5rem;
		border: 1px solid #91a1ea55;
		border-radius: 0.48rem;
		padding: 0.4rem 0.65rem;
		color: #d4ddf6;
		cursor: pointer;
		text-align: left;
	}
	button:hover,
	button[aria-pressed='true'] {
		background: #9692ff26;
		color: #f4f4ff;
	}
	.answer {
		min-height: 7.5rem;
		padding: 1rem;
		color: #e1e6f8;
		line-height: 1.65;
	}
	.references {
		display: flex;
		flex-wrap: wrap;
		gap: 0.45rem;
		padding: 0 1rem 1rem;
	}
	.references button {
		min-height: 2.1rem;
		font:
			0.72rem ui-monospace,
			monospace;
	}
	.document + .document {
		border-top: 1px solid #91a1ea35;
	}
	.document-toggle {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		width: 100%;
		padding: 0.8rem 1rem;
		text-align: left;
		cursor: pointer;
	}
	.document-toggle strong {
		display: block;
		margin-top: 0.25rem;
	}
	.document-toggle :global(svg) {
		flex: none;
		color: #b9b9ff;
	}
	.document-detail {
		padding: 0 1rem 1rem;
		line-height: 1.65;
		color: #d3dbf2;
	}
	.metadata {
		margin-top: 0.6rem;
		color: #b7c1dc;
		font-size: 0.72rem;
	}
	@media (min-width: 48rem) {
		.demo-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (prefers-reduced-motion: no-preference) {
		.answer p {
			animation: answer-in 280ms var(--nd-ease) both;
		}
	}
	@keyframes answer-in {
		from {
			opacity: 0;
			transform: translateY(0.35rem);
		}
	}
</style>
