<script lang="ts">
	// The Terms and Conditions in a dialog, read from the repository (`terms.svelte.ts`). Mounted
	// once in the root layout; `openTerms()` shows it from the Welcome page and Settings > About.
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { openExternal } from '$lib/api';
	import { t } from '$lib/i18n.svelte';
	import { inline, type TermsBlock } from '$lib/terms';
	import { loadTerms, terms } from '$lib/terms.svelte';
	import LucidLoader from './LucidLoader.svelte';

	// A string, not a block, can carry a link: open it in the real browser, never in the webview.
	function go(e: MouseEvent, href: string) {
		e.preventDefault();
		openExternal(href);
	}
</script>

{#snippet spans(text: string)}
	{#each inline(text) as s, i (i)}
		{#if s.href}
			<a href={s.href} class="text-primary underline underline-offset-2" onclick={(e) => go(e, s.href!)}
				>{s.text}</a
			>
		{:else if s.bold}
			<strong class="font-semibold text-foreground">{s.text}</strong>
		{:else}
			{s.text}
		{/if}
	{/each}
{/snippet}

{#snippet block(b: TermsBlock)}
	{#if b.kind === 'h1'}
		<h2 class="font-heading mb-3 text-xl font-bold">{@render spans(b.text)}</h2>
	{:else if b.kind === 'h2'}
		<h3 class="font-heading mt-6 mb-2 text-base font-semibold">{@render spans(b.text)}</h3>
	{:else if b.kind === 'h3'}
		<h4 class="mt-4 mb-1 text-sm font-semibold">{@render spans(b.text)}</h4>
	{:else if b.kind === 'li'}
		<p class="mb-1.5 flex gap-2 text-sm leading-relaxed text-muted-foreground">
			<span aria-hidden="true" class="text-primary">•</span>
			<span>{@render spans(b.text)}</span>
		</p>
	{:else if b.kind === 'rule'}
		<hr class="my-4 border-border" />
	{:else}
		<p class="mb-2.5 text-sm leading-relaxed text-muted-foreground">{@render spans(b.text)}</p>
	{/if}
{/snippet}

<Dialog.Root bind:open={terms.open}>
	<Dialog.Content class="flex max-h-[80vh] flex-col gap-0 p-0 sm:max-w-xl">
		<Dialog.Header class="border-b px-6 py-4">
			<Dialog.Title>{t('terms.title')}</Dialog.Title>
		</Dialog.Header>
		<div class="min-h-40 flex-1 overflow-y-auto px-6 py-5">
			{#if terms.blocks.length}
				{#each terms.blocks as b, i (i)}
					{@render block(b)}
				{/each}
			{:else if terms.failed}
				<div class="flex flex-col items-center gap-3 py-8 text-center">
					<p class="text-sm text-muted-foreground">{t('terms.load_failed')}</p>
					<Button variant="outline" onclick={() => loadTerms(true)}>{t('common.try_again')}</Button>
				</div>
			{:else}
				<div class="flex justify-center py-10"><LucidLoader /></div>
			{/if}
		</div>
		<Dialog.Footer class="border-t px-6 py-3">
			<Button variant="ghost" onclick={() => (terms.open = false)}>{t('terms.close')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
