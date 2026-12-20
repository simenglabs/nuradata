import { prefersReducedMotion } from 'svelte/motion';
import { cubicOut } from 'svelte/easing';
import type { TransitionConfig } from 'svelte/transition';

/** Durasi animasi; 0 bila pengguna meminta gerakan dikurangi. */
export const dur = (ms: number) => (prefersReducedMotion.current ? 0 : ms);

/** Kurva halus yang sama dengan --nd-ease di CSS. */
export const ease = cubicOut;

/** Muncul: fade + skala + geser kecil dari sisi asal (popover, menu, listbox). */
export function pop(
	node: Element,
	{
		duration = 200,
		from = 'top',
		scale = 0.96
	}: {
		duration?: number;
		from?: 'top' | 'bottom';
		scale?: number;
	} = {}
): TransitionConfig {
	const dy = from === 'top' ? -6 : 6;
	return {
		duration: dur(duration),
		easing: cubicOut,
		css: (t, u) =>
			`opacity:${t};transform:translateY(${u * dy}px) scale(${scale + (1 - scale) * t});transform-origin:${from === 'top' ? 'top' : 'bottom'} center`
	};
}

/** Kilau kaca mengikuti pointer: set --mx/--my (px) pada elemen ber-kelas .nd-sheen. */
export function sheen(node: HTMLElement) {
	if (!matchMedia('(hover: hover) and (pointer: fine)').matches) return;
	let frame = 0;
	const move = (e: PointerEvent) => {
		cancelAnimationFrame(frame);
		frame = requestAnimationFrame(() => {
			const r = node.getBoundingClientRect();
			node.style.setProperty('--mx', `${e.clientX - r.left}px`);
			node.style.setProperty('--my', `${e.clientY - r.top}px`);
		});
	};
	node.addEventListener('pointermove', move);
	return () => {
		cancelAnimationFrame(frame);
		node.removeEventListener('pointermove', move);
	};
}

/**
 * Pindahkan elemen ke <body>. Lapisan mengambang (popover, listbox) tidak boleh berada
 * di dalam elemen kaca lain: backdrop-filter bersarang tidak membiaskan halaman, dan
 * position: fixed menjadi relatif terhadap leluhur yang ber-backdrop-filter/transform.
 */
export function portal(node: HTMLElement) {
	document.body.appendChild(node);
	return () => node.remove();
}
