// Self-check for the Terms parser (`terms.ts`), run by `pnpm test`:
//
//     node --experimental-strip-types ui/src/lib/terms.check.ts
import { inline, parseTerms } from './terms.ts';

function eq<T>(got: T, want: T, what: string): void {
	const [g, w] = [JSON.stringify(got), JSON.stringify(want)];
	if (g !== w) throw new Error(`FAIL: ${what}: got ${g}, want ${w}`);
}

eq(
	parseTerms('# Title\r\n\r\nOne line\r\nsecond line.\r\n\r\n- a\r\n- b\r\n\r\n---\r\n## Next'),
	[
		{ kind: 'h1', text: 'Title' },
		{ kind: 'p', text: 'One line second line.' },
		{ kind: 'li', text: 'a' },
		{ kind: 'li', text: 'b' },
		{ kind: 'rule' },
		{ kind: 'h2', text: 'Next' }
	],
	'headings, bullets, rules and wrapped paragraphs'
);

eq(
	inline('Read **this** at [the repo](https://example.com/x) now'),
	[
		{ text: 'Read ' },
		{ text: 'this', bold: true },
		{ text: ' at ' },
		{ text: 'the repo', href: 'https://example.com/x' },
		{ text: ' now' }
	],
	'bold and links are split out'
);
eq(inline('plain'), [{ text: 'plain' }], 'plain text is one span');

console.log('ok');
