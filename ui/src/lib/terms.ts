// Parsing for the Terms text (`terms.svelte.ts` fetches it). Plain TypeScript so a self-check can
// run it under Node (`terms.check.ts`).

export type TermsBlock =
	| { kind: 'h1' | 'h2' | 'h3'; text: string }
	| { kind: 'p'; text: string }
	| { kind: 'li'; text: string }
	| { kind: 'rule' };

/**
 * The few Markdown shapes TERMS.md uses: `#`, `##`, `###` headings, `- ` bullets, `---` rules and
 * paragraphs. Hard-wrapped lines join into one paragraph; a blank line ends it. Inline `**bold**`
 * and `[text](url)` are left for `inline` to split, so a block is still a plain string.
 */
export function parseTerms(md: string): TermsBlock[] {
	const out: TermsBlock[] = [];
	let para: string[] = [];
	const flush = () => {
		if (para.length) out.push({ kind: 'p', text: para.join(' ') });
		para = [];
	};
	for (const raw of md.replace(/\r\n?/g, '\n').split('\n')) {
		const line = raw.trim();
		if (!line) {
			flush();
			continue;
		}
		const h = /^(#{1,3})\s+(.*)$/.exec(line);
		if (h) {
			flush();
			out.push({ kind: `h${h[1].length}` as 'h1' | 'h2' | 'h3', text: h[2] });
		} else if (/^(-{3,}|\*{3,})$/.test(line)) {
			flush();
			out.push({ kind: 'rule' });
		} else if (/^[-*]\s+/.test(line)) {
			flush();
			out.push({ kind: 'li', text: line.replace(/^[-*]\s+/, '') });
		} else {
			para.push(line);
		}
	}
	flush();
	return out;
}

export type Span = { text: string; bold?: boolean; href?: string };

/** `**bold**` and `[label](https://…)` inside one block; everything else is plain text. */
export function inline(text: string): Span[] {
	const spans: Span[] = [];
	const re = /\*\*(.+?)\*\*|\[([^\]]+)\]\((https?:\/\/[^)\s]+)\)/g;
	let last = 0;
	for (let m = re.exec(text); m; m = re.exec(text)) {
		if (m.index > last) spans.push({ text: text.slice(last, m.index) });
		spans.push(m[1] !== undefined ? { text: m[1], bold: true } : { text: m[2], href: m[3] });
		last = m.index + m[0].length;
	}
	if (last < text.length) spans.push({ text: text.slice(last) });
	return spans;
}
