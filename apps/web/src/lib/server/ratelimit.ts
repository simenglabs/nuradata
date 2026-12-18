/** Rate limit token-bucket di memori (per proses server). */
export class Limiter {
	#buckets = new Map<string, { tokens: number; at: number }>();
	readonly #perMs: number;
	readonly #burst: number;

	constructor(perMinute: number, burst: number) {
		this.#perMs = perMinute / 60_000;
		this.#burst = burst;
	}

	/** `0` = boleh; selain itu detik sampai boleh mencoba lagi. */
	take(key: string): number {
		const now = Date.now();
		if (this.#buckets.size > 50_000) {
			const idle = this.#burst / this.#perMs;
			for (const [k, b] of this.#buckets) if (now - b.at > idle) this.#buckets.delete(k);
		}
		const b = this.#buckets.get(key) ?? { tokens: this.#burst, at: now };
		b.tokens = Math.min(this.#burst, b.tokens + (now - b.at) * this.#perMs);
		b.at = now;
		this.#buckets.set(key, b);
		if (b.tokens >= 1) {
			b.tokens -= 1;
			return 0;
		}
		return Math.max(1, Math.ceil((1 - b.tokens) / this.#perMs / 1000));
	}
}

/** Percobaan masuk per IP (dan per email, agar satu akun tak bisa ditebak dari banyak IP). */
export const loginByIp = new Limiter(10, 5);
export const loginByEmail = new Limiter(10, 5);
/** Pendaftaran akun per IP. */
export const registerByIp = new Limiter(5, 3);

export const tooMany = (wait: number) => `Terlalu banyak percobaan. Coba lagi dalam ${wait} detik.`;
