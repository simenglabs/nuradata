<script lang="ts">
	// Pratinjau dashboard yang sengaja abstrak: menunjukkan bentuk produk, bukan data.
	const sentiment = [
		{ label: 'Netral', pct: 60, cls: 'bg-neutral' },
		{ label: 'Negatif', pct: 22, cls: 'bg-negative' },
		{ label: 'Positif', pct: 18, cls: 'bg-positive' }
	];
	const topics = [92, 74, 61, 48];
	const pts = Array.from(
		{ length: 30 },
		(_, i) => 40 + Math.sin(i / 3) * 14 + Math.cos(i / 1.7) * 8 + i * 0.8
	);
	const path = pts.map((v, i) => `${i === 0 ? 'M' : 'L'}${(i / 29) * 300} ${100 - v}`).join(' ');
	const area = `${path} L300 100 L0 100 Z`;
</script>

<div
	class="overflow-hidden rounded-md bg-ink-900 text-alabaster-200 shadow-[0_24px_60px_-20px_rgb(35_43_49/0.55)]"
	aria-hidden="true"
>
	<div class="rule-forest flex items-center gap-2 border-b px-4 py-3">
		<span class="size-2.5 rounded-full bg-ink-600"></span>
		<span class="size-2.5 rounded-full bg-ink-600"></span>
		<span class="size-2.5 rounded-full bg-ink-600"></span>
		<span class="ml-3 font-label text-sm tracking-wider text-alabaster-400 uppercase">
			Nuradata 360
		</span>
	</div>

	<div class="grid gap-px bg-forest-500/40 md:grid-cols-3">
		<!-- Tren -->
		<div class="bg-ink-900 p-6 md:col-span-2">
			<p class="eyebrow text-sm text-alabaster-400">Tren percakapan</p>
			<svg viewBox="0 0 300 100" preserveAspectRatio="none" class="mt-4 h-40 w-full">
				<defs>
					<linearGradient id="vol" x1="0" y1="0" x2="0" y2="1">
						<stop offset="0" stop-color="#fffd73" stop-opacity=".25" />
						<stop offset="1" stop-color="#fffd73" stop-opacity="0" />
					</linearGradient>
				</defs>
				{#each [25, 50, 75] as y (y)}
					<line
						x1="0"
						x2="300"
						y1={y}
						y2={y}
						stroke="#60746d"
						stroke-opacity=".35"
						stroke-dasharray="2 4"
					/>
				{/each}
				<path d={area} fill="url(#vol)" />
				<path
					d={path}
					fill="none"
					stroke="#fffd73"
					stroke-width="1.5"
					vector-effect="non-scaling-stroke"
				/>
			</svg>
		</div>

		<!-- Sentimen + topik -->
		<div class="flex flex-col gap-8 bg-ink-900 p-6">
			<div>
				<p class="eyebrow text-sm text-alabaster-400">Sentimen</p>
				<div class="mt-4 flex h-2.5 overflow-hidden rounded-full">
					{#each sentiment as s (s.label)}
						<div class={s.cls} style="width:{s.pct}%"></div>
					{/each}
				</div>
				<div class="mt-3 flex gap-4 text-sm">
					{#each sentiment as s (s.label)}
						<span class="flex items-center gap-2">
							<span class="size-2 rounded-full {s.cls}"></span>{s.label}
						</span>
					{/each}
				</div>
			</div>
			<div>
				<p class="eyebrow text-sm text-alabaster-400">Isu yang naik</p>
				<ul class="mt-4 space-y-3">
					{#each topics as w, i (i)}
						<li class="flex items-center gap-3">
							<span class="h-2 rounded-full bg-alabaster-200/25" style="width:{w * 0.55}%"></span>
							<span class="h-1 flex-1 rounded-full bg-ink-700">
								<span class="block h-1 rounded-full bg-forest-300" style="width:{w}%"></span>
							</span>
						</li>
					{/each}
				</ul>
			</div>
		</div>
	</div>
</div>
