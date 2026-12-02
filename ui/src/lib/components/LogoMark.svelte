<script module lang="ts">
	// Lucid's logo: a rounded "L" stroke and a dot, in the 1024 viewport of the Android app's
	// launcher icon. `LOGO_VIEWBOX` crops it to the glyph so it fills a square.
	export const LOGO_VIEWBOX = '262 262 500 500';
	export const STROKE = 'M337 327L337 517A180 180 0 0 0 517 697';
	export const DOT = { cx: 687, cy: 377, r: 62 };
</script>

<script lang="ts">
	// The logo in one colour (`currentColor`), for cover placeholders: inline so it takes a theme
	// token, which an <img> of the favicon can't.
	let { class: className = '' }: { class?: string } = $props();
</script>

<svg viewBox={LOGO_VIEWBOX} fill="none" aria-hidden="true" class={className}>
	<path d={STROKE} stroke="currentColor" stroke-width="120" stroke-linecap="round" stroke-linejoin="round" />
	<circle cx={DOT.cx} cy={DOT.cy} r={DOT.r} fill="currentColor" />
</svg>
