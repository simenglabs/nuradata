import { error, isHttpError, json } from '@sveltejs/kit';
import { requireMenu } from '#lib/server/guard.js';
import { apiGet } from '#lib/server/api.js';
import type { ChatReply } from '#lib/components/chat/types.js';
import type { RequestHandler } from './$types';

/** Perencana + alat data + penulis; tiap panggilan model bisa butuh waktu, plus fallback. */
const CHAT_TIMEOUT_MS = 80_000;

/** Pertanyaan chatbot: browser → (POST, same-origin) → API (GET). */
export const POST: RequestHandler = async ({ locals, url, request }) => {
	requireMenu(locals, url, 'dashboard.chat', { upgrade: false });
	const body = (await request.json().catch(() => null)) as {
		q?: unknown;
		context?: unknown;
	} | null;
	const q = typeof body?.q === 'string' ? body.q.trim().slice(0, 500) : '';
	const context = typeof body?.context === 'string' ? body.context.trim().slice(0, 600) : '';
	if (!q) error(400, 'Pertanyaan kosong.');
	try {
		return json(await apiGet<ChatReply>(locals, '/api/v1/chat', { q, context }, CHAT_TIMEOUT_MS));
	} catch (e) {
		const message = isHttpError(e) ? e.body.message : 'Asisten tidak dapat dihubungi.';
		return json({ status: 'failed', message } satisfies ChatReply);
	}
};
