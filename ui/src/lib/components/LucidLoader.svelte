<script lang="ts">
	import { t } from '$lib/i18n.svelte';
	import { cn } from '$lib/utils';
	import { LOGO_VIEWBOX, STROKE, DOT } from './LogoMark.svelte';

	// Lucid's loader, from the logo: the "L" traces itself, the dot lands at its end, then both fade
	// and it starts again. One colour, `currentColor` (the accent unless the caller says otherwise).
	//
	// Paint only, no transform: the stroke moves by its dash offset, so it never makes a layer, and
	// a scroller painted after it keeps its scrollbar on WebKitGTK (docs/UI-PERFORMANCE.md, #343).
	let { class: className = '' }: { class?: string } = $props();
</script>

<svg
	viewBox={LOGO_VIEWBOX}
	role="status"
	aria-label={t('common.loading')}
	class={cn('size-12 shrink-0 text-primary', className)}
>
	<path class="stroke" d={STROKE} pathLength="1" />
	<circle class="dot" cx={DOT.cx} cy={DOT.cy} r={DOT.r} />
</svg>

<style>
	.stroke {
		fill: none;
		stroke: currentColor;
		stroke-width: 120;
		stroke-linecap: round;
		stroke-linejoin: round;
		stroke-dasharray: 1 1;
		animation: stroke-trace 1.6s ease-in-out infinite;
	}
	.dot {
		fill: currentColor;
		animation: dot-land 1.6s ease-in-out infinite;
	}
	/* The stroke draws over the first 55%, holds, and both fade from 80%. */
	@keyframes stroke-trace {
		0% {
			stroke-dashoffset: 1;
			opacity: 1;
		}
		55%,
		80% {
			stroke-dashoffset: 0;
			opacity: 1;
		}
		100% {
			stroke-dashoffset: 0;
			opacity: 0;
		}
	}
	@keyframes dot-land {
		0%,
		50% {
			opacity: 0;
		}
		62%,
		80% {
			opacity: 1;
		}
		100% {
			opacity: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.stroke,
		.dot {
			animation: none;
			stroke-dashoffset: 0;
			opacity: 1;
		}
	}
</style>
