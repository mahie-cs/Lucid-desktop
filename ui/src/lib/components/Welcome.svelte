<script lang="ts">
	// What a signed-out Lucid shows instead of the app: tilted columns of pictures drifting past, the
	// logo, one button. Lucid is for a Google account's YouTube Music, so there is nothing else to
	// do here until signed in (the Android app's welcome screen, for a desktop window).
	import * as api from '$lib/api';
	import { t } from '$lib/i18n.svelte';
	import { openTerms } from '$lib/terms.svelte';
	import { Button } from '$lib/components/ui/button';
	import LogoMark from './LogoMark.svelte';

	const PICTURES = Array.from({ length: 9 }, (_, i) => `/welcome/welcome_${i + 1}.jpg`);
	// Five columns, each a different slice of the nine so neighbours don't repeat. Every column
	// holds its pictures twice: the drift is half the strip, so the loop has no seam.
	const COLUMNS = Array.from({ length: 5 }, (_, c) =>
		Array.from({ length: 6 }, (_, i) => PICTURES[(c * 2 + i * 4 + (i > 2 ? 1 : 0)) % PICTURES.length])
	);
</script>

<div class="relative flex min-h-0 flex-1 items-center justify-center overflow-hidden">
	<!-- The pictures: rotated as one sheet, so every column leans the same way. Decoration only. -->
	<div aria-hidden="true" class="pointer-events-none absolute inset-0 flex items-center justify-center">
		<div class="sheet flex gap-3">
			{#each COLUMNS as col, c (c)}
				<div class="column" class:up={c % 2 === 1} style="--speed:{34 + (c % 3) * 6}s">
					<div class="strip flex flex-col gap-3">
						{#each [...col, ...col] as src, i (i)}
							<img
								{src}
								alt=""
								draggable="false"
								class="h-80 w-36 shrink-0 rounded-2xl object-cover"
							/>
						{/each}
					</div>
				</div>
			{/each}
		</div>
	</div>
	<!-- Dims the sheet toward the background so the text on top reads in light and dark. -->
	<div
		aria-hidden="true"
		class="absolute inset-0"
		style="background:radial-gradient(ellipse at center, color-mix(in oklab, var(--background) 92%, transparent) 0%, color-mix(in oklab, var(--background) 78%, transparent) 45%, color-mix(in oklab, var(--background) 35%, transparent) 100%)"
	></div>

	<div class="relative flex w-full max-w-sm flex-col items-center px-6 text-center">
		<LogoMark class="mb-5 size-16 text-primary" />
		<h1 class="font-heading text-4xl font-bold tracking-tight">Lucid</h1>
		<p class="mt-2 text-sm text-muted-foreground">{t('welcome.tagline')}</p>
		<Button class="mt-7 h-11 w-full text-sm font-semibold" onclick={() => api.loginWebview()}>
			{t('welcome.continue')}
		</Button>
		<p class="mt-4 text-xs leading-relaxed text-muted-foreground">
			{t('welcome.terms_prefix')}<button
				type="button"
				class="cursor-pointer text-foreground underline underline-offset-2 hover:text-primary"
				onclick={openTerms}>{t('welcome.terms_link')}</button
			>{t('welcome.terms_suffix')}
		</p>
	</div>
</div>

<style>
	.sheet {
		transform: rotate(-14deg) scale(1.25);
	}
	.column {
		height: 60rem;
		overflow: hidden;
	}
	/* Half the strip is one set of pictures, so moving by half and restarting is invisible. */
	.strip {
		animation: drift var(--speed) linear infinite;
	}
	.up .strip {
		animation-direction: reverse;
	}
	@keyframes drift {
		from {
			transform: translateY(0);
		}
		to {
			transform: translateY(-50%);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.strip {
			animation: none;
		}
	}
</style>
