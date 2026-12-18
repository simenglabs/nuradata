// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
import type PocketBase from 'pocketbase';
import type { SessionUser } from '#lib/server/pocketbase.js';

declare global {
	namespace App {
		// interface Error {}
		interface Locals {
			pb: PocketBase;
			user: SessionUser | null;
		}
		interface PageData {
			user: SessionUser | null;
		}
		// interface PageState {}
		// interface Platform {}
	}
}

export {};
