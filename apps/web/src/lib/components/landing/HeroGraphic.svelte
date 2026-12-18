<script lang="ts">
	// Ilustrasi garis putih di atas charcoal: (1) aliran artikel/percakapan yang
	// masuk, (2) radar 360° yang memetakan entitas & sentimen. Bar pemindai
	// putih bergerak horizontal, seperti motif hero pada referensi.
	type Card = { w: number; tone: 'pos' | 'neu' | 'neg'; lines: number };
	const cards: Card[] = [
		{ w: 150, tone: 'neu', lines: 3 },
		{ w: 120, tone: 'neg', lines: 2 },
		{ w: 170, tone: 'pos', lines: 3 },
		{ w: 130, tone: 'neu', lines: 2 },
		{ w: 150, tone: 'neg', lines: 3 },
		{ w: 120, tone: 'pos', lines: 2 }
	];
	const toneColor = {
		pos: 'var(--color-positive)',
		neu: 'var(--color-neutral)',
		neg: 'var(--color-negative)'
	};
	let x = 0;
	const laid = cards.map((c) => {
		const out = { ...c, x };
		x += c.w + 18;
		return out;
	});
	const trackW = x;

	const nodes = [
		{ a: 20, r: 70, label: 'a', t: 'pos' },
		{ a: 75, r: 105, label: 'b', t: 'neg' },
		{ a: 140, r: 82, label: 'c', t: 'neu' },
		{ a: 200, r: 112, label: 'd', t: 'neu' },
		{ a: 255, r: 64, label: 'e', t: 'pos' },
		{ a: 310, r: 98, label: 'f', t: 'neg' }
	] as const;
	const pt = (a: number, r: number) => {
		const rad = ((a - 90) * Math.PI) / 180;
		return { x: 352 + r * Math.cos(rad), y: 175 + r * Math.sin(rad) };
	};
</script>

<div class="relative overflow-hidden" aria-hidden="true">
	<!-- Panel atas: aliran data -->
	<div class="rule-forest relative border-x">
		<svg viewBox="0 0 704 200" class="block w-full">
			<defs>
				<clipPath id="feedclip"><rect x="0" y="0" width="704" height="200" /></clipPath>
				<linearGradient id="fadeEdge" x1="0" x2="1">
					<stop offset="0" stop-color="#232b31" />
					<stop offset=".12" stop-color="#232b31" stop-opacity="0" />
					<stop offset=".88" stop-color="#232b31" stop-opacity="0" />
					<stop offset="1" stop-color="#232b31" />
				</linearGradient>
			</defs>
			<!-- garis dasar -->
			<g stroke="#60746d" stroke-opacity=".45" stroke-dasharray="2 6">
				<line x1="0" y1="44" x2="704" y2="44" />
				<line x1="0" y1="156" x2="704" y2="156" />
			</g>
			<g clip-path="url(#feedclip)">
				<g class="animate-flow" style="--flow-distance: -{trackW}px">
					{#each [0, trackW] as offset (offset)}
						{#each laid as c, i (i)}
							<g transform="translate({c.x + offset} 62)" fill="none" stroke="#fff">
								<rect width={c.w} height="76" rx="4" stroke-opacity=".85" />
								<circle cx="14" cy="15" r="4" fill={toneColor[c.tone]} stroke="none" />
								<line x1="26" y1="15" x2={c.w - 40} y2="15" stroke-opacity=".9" />
								{#each Array.from({ length: c.lines }, (_, k) => k) as k (k)}
									<line
										x1="12"
										y1={34 + k * 13}
										x2={c.w - 12 - ((k * 23) % 40)}
										y2={34 + k * 13}
										stroke-opacity=".35"
									/>
								{/each}
							</g>
						{/each}
					{/each}
				</g>
			</g>
			<rect width="704" height="200" fill="url(#fadeEdge)" />
		</svg>
	</div>

	<!-- Panel bawah: radar 360° -->
	<div class="rule-forest relative border-x border-t">
		<svg viewBox="0 0 704 350" class="block w-full">
			<g fill="none" stroke="#fff">
				{#each [40, 80, 120, 150] as r, i (r)}
					<circle
						cx="352"
						cy="175"
						{r}
						stroke-opacity={0.12 + i * 0.08}
						stroke-dasharray={i === 3 ? '3 5' : undefined}
					/>
				{/each}
				{#each [0, 45, 90, 135] as a (a)}
					<line
						x1={pt(a, 150).x}
						y1={pt(a, 150).y}
						x2={pt(a + 180, 150).x}
						y2={pt(a + 180, 150).y}
						stroke-opacity=".12"
					/>
				{/each}
			</g>
			<!-- sapuan radar -->
			<g style="transform-origin: 352px 175px" class="animate-[spin_9s_linear_infinite]">
				<path d="M352 175 L352 25 A150 150 0 0 1 458 69 Z" fill="url(#sweep)" />
				<line x1="352" y1="175" x2="352" y2="25" stroke="#fffd73" stroke-opacity=".8" />
			</g>
			<defs>
				<linearGradient id="sweep" x1="0" y1="0" x2="1" y2="0">
					<stop offset="0" stop-color="#fffd73" stop-opacity=".22" />
					<stop offset="1" stop-color="#fffd73" stop-opacity="0" />
				</linearGradient>
			</defs>
			{#each nodes as n, i (n.label)}
				{@const p = pt(n.a, n.r)}
				<line x1="352" y1="175" x2={p.x} y2={p.y} stroke="#fff" stroke-opacity=".22" />
				<g transform="translate({p.x} {p.y})">
					<circle
						r="9"
						fill={toneColor[n.t]}
						fill-opacity=".25"
						class="animate-pulse-soft"
						style="transform-box: fill-box; transform-origin: center; animation-delay: {i * 0.45}s"
					/>
					<circle r="3.5" fill={toneColor[n.t]} />
				</g>
			{/each}
			<circle cx="352" cy="175" r="16" fill="#232b31" stroke="#fff" />
			<circle cx="352" cy="175" r="4" fill="#fffd73" />
		</svg>
	</div>

	<!-- Bar pemindai -->
	<div class="pointer-events-none absolute inset-0 z-10">
		<div class="h-full w-full animate-scan">
			<div class="h-full w-0.5 bg-white shadow-[0_2px_12px_#fff]"></div>
		</div>
	</div>
</div>
