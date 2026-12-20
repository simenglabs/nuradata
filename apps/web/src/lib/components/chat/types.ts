/** Blok hasil chatbot dari API `/api/v1/chat` (lihat `chat_tools.rs`). */
export type ValueFormat =
	'text' | 'int' | 'idr' | 'idr_big' | 'pct' | 'mult' | 'date' | 'sentiment' | 'ticker';
export type Scalar = string | number | null;

export type StatsBlock = {
	type: 'stats';
	items: { label: string; value: Scalar; format: ValueFormat }[];
};
export type ChartKind = 'line' | 'area' | 'bar' | 'hbar' | 'stacked_bar' | 'donut' | 'scatter';
export type ColumnRef = { key: string; label: string; format: ValueFormat };
/** Titik: [kategori/tanggal, nilai] — scatter: [x, y, label]. */
export type Point = [string, number | null] | [number, number, string];
export type ChartBlock = {
	type: 'chart';
	kind: ChartKind;
	title: string;
	x: ColumnRef;
	/** Scatter: kolom sumbu Y. */
	y?: ColumnRef;
	/** Format nilai (semua seri berformat sama: satu sumbu). */
	format: ValueFormat;
	series: { name: string; key?: string; points: Point[] }[];
};
export type TableBlock = {
	type: 'table';
	title: string;
	columns: { key: string; label: string; format: ValueFormat }[];
	rows: Record<string, Scalar>[];
};
export type SentimentBlock = {
	type: 'sentiment';
	title: string;
	counts: { pos: number; neu: number; neg: number };
};
export type TextBlock = { type: 'text'; content: string };
export type LinkBlock = { type: 'link'; label: string; ticker: string };
export type ChatBlock =
	StatsBlock | ChartBlock | TableBlock | SentimentBlock | TextBlock | LinkBlock;

export type ChatReply = {
	status: 'ok' | 'partial' | 'failed' | 'disabled';
	answer?: string | null;
	blocks?: ChatBlock[];
	tools?: { name: string; args: Record<string, unknown> }[];
	model?: string | null;
	message?: string | null;
	/** `ai`: visual dipilih model; `auto`: dipilih otomatis dari bentuk data. */
	visual_source?: 'ai' | 'auto';
	/** Token model yang dipakai untuk jawaban ini (0 = sapaan/cache). */
	usage?: { prompt: number; completion: number };
};
