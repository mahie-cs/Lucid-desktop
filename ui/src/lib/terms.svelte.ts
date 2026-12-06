// The Terms and Conditions, read from the repo's TERMS.md rather than bundled, so a change to the
// text reaches everyone without a release (the same approach as Lucid on Android). Shown from the
// Welcome page and from Settings > About; the dialog itself lives in the root layout.

/** Raw file on the default branch. GitHub serves it with `Access-Control-Allow-Origin: *`. */
import { parseTerms, type TermsBlock } from './terms';

export const TERMS_URL = 'https://raw.githubusercontent.com/mahie-cs/Lucid-desktop/main/TERMS.md';

export const terms = $state({
	open: false,
	loading: false,
	failed: false,
	blocks: [] as TermsBlock[]
});

/** Fetch once; a failed load can be retried. */
export async function loadTerms(force = false): Promise<void> {
	if (terms.loading || (terms.blocks.length && !force)) return;
	terms.loading = true;
	terms.failed = false;
	try {
		const res = await fetch(TERMS_URL, { cache: 'no-cache' });
		if (!res.ok) throw new Error(String(res.status));
		const blocks = parseTerms(await res.text());
		if (!blocks.length) throw new Error('empty');
		terms.blocks = blocks;
	} catch {
		terms.failed = true;
	} finally {
		terms.loading = false;
	}
}

export function openTerms(): void {
	terms.open = true;
	void loadTerms();
}
