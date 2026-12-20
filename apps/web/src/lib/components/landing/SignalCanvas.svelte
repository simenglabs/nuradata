<script lang="ts">
	import { onMount } from 'svelte';
	import Asset3D from '../ui/Asset3D.svelte';
	import type { createSignalScene } from './signal-scene.js';

	let {
		progress,
		poster
	}: { progress: number; poster: 'orbit' | 'understand' | 'globe' | 'deliver' } = $props();
	let canvas: HTMLCanvasElement;
	let ready = $state(false);

	onMount(() => {
		const motion = matchMedia('(prefers-reduced-motion: reduce)');
		let scene: ReturnType<typeof createSignalScene> | undefined;
		let visible = false;
		let mounted = true;
		let starting = false;
		let failed = false;
		let contextLost = false;
		let frame = 0;
		let x = 0;
		let y = 0;

		const playing = () => visible && !document.hidden && !motion.matches && !contextLost;

		function draw(time: number) {
			frame = 0;
			if (!scene || !playing()) return;
			scene.draw(time, progress, x, y);
			ready = true;
			frame = requestAnimationFrame(draw);
		}

		async function start() {
			if (!playing() || starting || failed) return;
			if (scene) {
				if (!frame) frame = requestAnimationFrame(draw);
				return;
			}
			starting = true;
			try {
				const { createSignalScene } = await import('./signal-scene.js');
				if (!mounted || !playing()) return;
				scene = createSignalScene(canvas);
				scene.resize();
				frame = requestAnimationFrame(draw);
			} catch {
				// The poster remains visible on clients without a usable WebGL context.
				failed = true;
			} finally {
				starting = false;
			}
		}

		function sync() {
			if (motion.matches) ready = false;
			if (playing()) void start();
			else if (frame) {
				cancelAnimationFrame(frame);
				frame = 0;
			}
		}

		function move(event: PointerEvent) {
			if (event.pointerType !== 'mouse') return;
			const bounds = canvas.getBoundingClientRect();
			x = (event.clientX - bounds.left) / bounds.width - 0.5;
			y = (event.clientY - bounds.top) / bounds.height - 0.5;
		}

		function leave() {
			x = 0;
			y = 0;
		}

		function loseContext(event: Event) {
			event.preventDefault();
			contextLost = true;
			ready = false;
			sync();
		}

		function restoreContext() {
			contextLost = false;
			sync();
		}

		const visibility = new IntersectionObserver(([entry]) => {
			visible = entry.isIntersecting;
			sync();
		});
		visibility.observe(canvas);
		const resize = new ResizeObserver(() => scene?.resize());
		resize.observe(canvas);
		motion.addEventListener('change', sync);
		document.addEventListener('visibilitychange', sync);
		canvas.addEventListener('pointermove', move);
		canvas.addEventListener('pointerleave', leave);
		canvas.addEventListener('webglcontextlost', loseContext);
		canvas.addEventListener('webglcontextrestored', restoreContext);

		return () => {
			mounted = false;
			cancelAnimationFrame(frame);
			visibility.disconnect();
			resize.disconnect();
			motion.removeEventListener('change', sync);
			document.removeEventListener('visibilitychange', sync);
			canvas.removeEventListener('pointermove', move);
			canvas.removeEventListener('pointerleave', leave);
			canvas.removeEventListener('webglcontextlost', loseContext);
			canvas.removeEventListener('webglcontextrestored', restoreContext);
			scene?.dispose();
		};
	});
</script>

<div class="scene-viewport relative isolate min-w-0 overflow-hidden" aria-hidden="true">
	{#if !ready}
		<div class="pointer-events-none absolute inset-0 grid place-items-center">
			<Asset3D name={poster} eager class="w-[67%] max-w-[23rem]" />
		</div>
	{/if}
	<canvas
		bind:this={canvas}
		class="absolute inset-0 block size-full motion-safe:transition-opacity {ready
			? 'opacity-100'
			: 'opacity-0'}"
	></canvas>
</div>

<style>
	.scene-viewport {
		height: clamp(14rem, 62vw, 25rem);
		background:
			radial-gradient(ellipse at 54% 45%, #3637729c, transparent 65%),
			radial-gradient(circle, #a8baff32 0.75px, transparent 0.9px) 0 0 / 21px 21px,
			linear-gradient(150deg, #10172e, #10182a);
	}

	@media (min-width: 64rem) {
		.scene-viewport {
			height: clamp(14rem, 53svh, 34rem);
		}
	}
</style>
