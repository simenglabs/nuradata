import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	POCKETBASE_URL: {
		description: 'URL server PocketBase untuk autentikasi pengguna (collection `users`).',
		schema: (value) => {
			if (!value) throw new Error('POCKETBASE_URL wajib diisi');
			const url = new URL(value);
			return url.origin;
		}
	},
	API_URL: {
		description: 'URL API Rust (apps/api) untuk data berita & sosial.',
		schema: (value) => new URL(value || 'http://127.0.0.1:8080').origin
	}
});
