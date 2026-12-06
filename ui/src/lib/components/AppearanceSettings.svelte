<script lang="ts">
	// The Appearance tab: light, dark or the system's, one accent colour, the zoom, and a few
	// switches for how the player behaves. That is all of Lucid's look; there are no preset themes.
	//
	// Writing the accent restyles the whole document (every token lives on <html>: 160-200 ms on
	// WebKitGTK, #217), so a colour drag only writes `draft`, and the app gets one write when the
	// pointer lets go (ColorPicker's `onchange`). A click on a swatch is one write too.
	import type { Snippet } from 'svelte';
	import { mode, setMode, userPrefersMode } from 'mode-watcher';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import {
		Tick02Icon,
		Sun01Icon,
		Moon02Icon,
		ComputerIcon,
		PlusSignIcon,
		MinusSignIcon,
		ArrowTurnBackwardIcon
	} from '@hugeicons/core-free-icons';
	import { Button } from '$lib/components/ui/button';
	import { Switch } from '$lib/components/ui/switch';
	import * as Select from '$lib/components/ui/select';
	import * as Popover from '$lib/components/ui/popover';
	import ColorPicker from '$lib/components/ColorPicker.svelte';
	import { LEVELS as ZOOM_LEVELS, setZoom, zoom } from '$lib/zoom.svelte';
	import { t } from '$lib/i18n.svelte';
	import {
		appearance,
		setAppearance,
		custom,
		effective,
		setCustom,
		resetCustom,
		onAccent,
		type Custom
	} from '$lib/theme.svelte';

	const GROUP = 'mb-7 last:mb-1';
	const LABEL =
		'mb-2 px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-muted-foreground';
	const CARD = 'divide-y divide-border/60 overflow-hidden rounded-xl border bg-card';

	const isDark = $derived(mode.current === 'dark');

	// What a drag in progress would set. Empty between drags.
	let draft = $state<{ accent?: string }>({});
	const live = $derived({ accent: draft.accent ?? custom.accent });

	function commit(patch: Partial<Custom>) {
		setCustom(patch);
		for (const k of Object.keys(patch)) delete draft[k as keyof typeof draft];
	}

	// Picked to hold up as a fill under white text in both modes (all of them get the light
	// foreground from `onAccent`). Anything else is one click away in the custom picker.
	const ACCENTS = [
		'#e11d48',
		'#ea580c',
		'#d97706',
		'#16a34a',
		'#0d9488',
		'#2563eb',
		'#7c3aed',
		'#db2777'
	];
	/** The accent a fresh install starts with (the default palette's --primary in layout.css). */
	const DEFAULT_ACCENT = 'oklch(0.514 0.222 16.935)';
	const accentNow = $derived(live.accent?.toLowerCase() ?? null);
	const customAccent = $derived(accentNow && !ACCENTS.includes(accentNow) ? accentNow : null);
	let pickerOpen = $state(false);

	const MODES = $derived([
		{ id: 'light', label: t('settings.themes.mode_light'), icon: Sun01Icon },
		{ id: 'dark', label: t('settings.themes.mode_dark'), icon: Moon02Icon },
		{ id: 'system', label: t('settings.themes.mode_system'), icon: ComputerIcon }
	] as const);

	const zoomIndex = $derived(Math.max(0, ZOOM_LEVELS.indexOf(zoom.level)));
	const pct = (level: number) => `${Math.round(level * 100)}%`;

	function resetAll() {
		resetCustom();
		draft = {};
	}
</script>

{#snippet row(o: {
	title: string;
	desc?: string;
	badge?: string;
	control?: Snippet;
	below?: Snippet;
})}
	<div data-setting-row class="px-4 py-3.5">
		<div class="flex min-h-8 items-center justify-between gap-4">
			<div class="flex min-w-0 items-center gap-2">
				<span class="text-sm font-medium">{o.title}</span>
				{#if o.badge}
					<span
						class="rounded-full bg-primary/12 px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-primary"
					>
						{o.badge}
					</span>
				{/if}
			</div>
			{#if o.control}
				<div class="shrink-0">{@render o.control()}</div>
			{/if}
		</div>
		{#if o.desc}
			<p class="mt-1 max-w-prose text-xs leading-relaxed text-muted-foreground">{o.desc}</p>
		{/if}
		{#if o.below}
			<div class="mt-3">{@render o.below()}</div>
		{/if}
	</div>
{/snippet}

{#snippet resetIcon(on: boolean, onclick: () => void)}
	<Button
		variant="ghost"
		size="icon-sm"
		class="text-muted-foreground {on ? '' : 'invisible'}"
		aria-label={t('common.reset')}
		title={t('common.reset')}
		{onclick}
	>
		<HugeiconsIcon icon={ArrowTurnBackwardIcon} size={15} strokeWidth={2} />
	</Button>
{/snippet}

<div class="relative min-w-0 flex-1 overflow-y-auto overflow-x-hidden px-6 py-5">
	<section class={GROUP}>
		<h3 class={LABEL}>{t('settings.sections.theme')}</h3>
		<div data-settings-card class={CARD}>
			{@render row({
				title: t('settings.themes.mode'),
				desc: t('settings.themes.mode_hint'),
				below: modePicker
			})}
		</div>
	</section>

	<section class={GROUP}>
		<h3 class={LABEL}>{t('settings.sections.colors')}</h3>
		<div data-settings-card class={CARD}>
			{@render row({
				title: t('settings.themes.primary_color'),
				desc: t('settings.themes.accent_hint'),
				below: accentSwatches
			})}
		</div>
	</section>

	<section class={GROUP}>
		<h3 class={LABEL}>{t('settings.sections.interface')}</h3>
		<div data-settings-card class={CARD}>
			{@render row({ title: t('settings.themes.zoom'), control: zoomStepper })}
			{@render row({
				title: t('settings.themes.blur_playlist_header'),
				desc: t('settings.themes.blur_playlist_header_hint'),
				control: blurHeaderSwitch
			})}
			{@render row({
				title: t('settings.themes.now_playing_pill'),
				desc: t('settings.themes.now_playing_pill_hint'),
				control: nowPlayingPillSwitch
			})}
		</div>
	</section>

	<section class={GROUP}>
		<h3 class={LABEL}>{t('settings.sections.player_view')}</h3>
		<div data-settings-card class={CARD}>
			{@render row({
				title: t('settings.themes.open_player'),
				desc: t('settings.themes.open_player_hint'),
				control: openPlayerSwitch
			})}
			{@render row({
				title: t('settings.themes.empty_click_player'),
				desc: t('settings.themes.empty_click_player_hint'),
				control: emptyClickSwitch
			})}
			{@render row({
				title: t('settings.themes.theater_clock'),
				desc: t('settings.themes.theater_clock_hint'),
				control: theaterClockSwitch
			})}
			{#if appearance.theaterClock}
				{@render row({ title: t('settings.themes.theater_clock_side'), control: theaterClockSideSelect })}
				{@render row({ title: t('settings.themes.theater_clock_format'), control: theaterClockFormatSelect })}
			{/if}
		</div>
	</section>
</div>

{#snippet modePicker()}
	<div class="inline-flex rounded-lg bg-muted p-0.5">
		{#each MODES as m (m.id)}
			<button
				type="button"
				onclick={() => setMode(m.id)}
				aria-pressed={userPrefersMode.current === m.id}
				class="flex cursor-pointer items-center gap-1.5 rounded-md px-2.5 py-1.5 text-xs font-medium transition-colors {userPrefersMode.current ===
				m.id
					? 'bg-background text-foreground shadow-sm'
					: 'text-muted-foreground hover:text-foreground'}"
			>
				<HugeiconsIcon icon={m.icon} size={14} strokeWidth={2} />
				{m.label}
			</button>
		{/each}
	</div>
{/snippet}

{#snippet accentSwatches()}
	<div class="flex flex-wrap items-center gap-2">
		<!-- Lucid's own accent: the one a fresh install starts with. -->
		<button
			type="button"
			onclick={() => commit({ accent: null })}
			aria-pressed={!accentNow}
			aria-label={t('settings.themes.accent_theme')}
			title={t('settings.themes.accent_theme')}
			style="background:{DEFAULT_ACCENT}; color:{onAccent(DEFAULT_ACCENT)}"
			class="flex size-7 cursor-pointer items-center justify-center rounded-full ring-offset-2 ring-offset-card {accentNow
				? ''
				: 'ring-2 ring-foreground/60'}"
		>
			{#if !accentNow}
				<HugeiconsIcon icon={Tick02Icon} size={14} strokeWidth={2.6} />
			{/if}
		</button>
		<span class="mx-0.5 h-5 w-px bg-border"></span>
		{#each ACCENTS as hex (hex)}
			<button
				type="button"
					onclick={() => commit({ accent: hex })}
				aria-pressed={accentNow === hex}
				aria-label="{t('a11y.choose_accent')}: {hex}"
				title={hex}
				class="flex size-7 cursor-pointer items-center justify-center rounded-full ring-offset-2 ring-offset-card {accentNow ===
				hex
					? 'ring-2 ring-foreground/60'
					: ''}"
				style="background:{hex}; color:{onAccent(hex)}"
			>
				{#if accentNow === hex}
					<HugeiconsIcon icon={Tick02Icon} size={14} strokeWidth={2.6} />
				{/if}
			</button>
		{/each}
		<Popover.Root
			bind:open={pickerOpen}
			onOpenChange={(o) => {
				if (!o) draft.accent = undefined;
			}}
		>
			<!-- A hue wheel until a colour of your own is picked, then that colour. -->
			<Popover.Trigger
					aria-label={t('a11y.choose_accent')}
				title={t('a11y.choose_accent')}
				class="flex size-7 cursor-pointer items-center justify-center rounded-full ring-offset-2 ring-offset-card {customAccent ||
				pickerOpen
					? 'ring-2 ring-foreground/60'
					: ''}"
				style={customAccent
					? `background:${customAccent}; color:${onAccent(customAccent)}`
					: 'background:conic-gradient(#f00,#ff0,#0f0,#0ff,#00f,#f0f,#f00); color:#fff'}
			>
				{#if customAccent}
					<HugeiconsIcon icon={Tick02Icon} size={14} strokeWidth={2.6} />
				{:else}
					<HugeiconsIcon icon={PlusSignIcon} size={14} strokeWidth={2.6} class="drop-shadow-sm" />
				{/if}
			</Popover.Trigger>
			<Popover.Content side="bottom" align="end" class="w-auto p-3">
				<ColorPicker
					value={custom.accent ?? effective.accent}
					oninput={(hex) => (draft.accent = hex)}
					onchange={(hex) => commit({ accent: hex })}
				/>
			</Popover.Content>
		</Popover.Root>
	</div>
{/snippet}

<!-- A stepper rather than a dropdown: the next size up or down is the usual change, and the middle
     shows where you are. Clicking the number goes back to 100%. -->
{#snippet zoomStepper()}
	<div class="flex items-center rounded-lg bg-muted p-0.5">
		<button
			type="button"
			onclick={() => setZoom(ZOOM_LEVELS[zoomIndex - 1])}
			disabled={zoomIndex === 0}
			aria-label={t('dialogs.shortcuts.zoom_out')}
			class="flex size-7 cursor-pointer items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-background hover:text-foreground disabled:pointer-events-none disabled:opacity-40"
		>
			<HugeiconsIcon icon={MinusSignIcon} size={14} strokeWidth={2.2} />
		</button>
		<button
			type="button"
			onclick={() => setZoom(1)}
			aria-label="{t('a11y.zoom')}: {pct(zoom.level)}"
			title={t('dialogs.shortcuts.reset_zoom')}
			class="h-7 w-14 cursor-pointer rounded-md text-xs font-medium tabular-nums transition-colors hover:bg-background"
		>
			{pct(zoom.level)}
		</button>
		<button
			type="button"
			onclick={() => setZoom(ZOOM_LEVELS[zoomIndex + 1])}
			disabled={zoomIndex === ZOOM_LEVELS.length - 1}
			aria-label={t('dialogs.shortcuts.zoom_in')}
			class="flex size-7 cursor-pointer items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-background hover:text-foreground disabled:pointer-events-none disabled:opacity-40"
		>
			<HugeiconsIcon icon={PlusSignIcon} size={14} strokeWidth={2.2} />
		</button>
	</div>
{/snippet}

{#snippet blurHeaderSwitch()}<Switch
		checked={appearance.blurPlaylistHeader}
		onCheckedChange={(on) => setAppearance({ blurPlaylistHeader: on })}
	/>{/snippet}
{#snippet nowPlayingPillSwitch()}<Switch
		checked={appearance.nowPlayingPill}
		onCheckedChange={(on) => setAppearance({ nowPlayingPill: on })}
	/>{/snippet}
{#snippet theaterClockSwitch()}<Switch
		checked={appearance.theaterClock}
		onCheckedChange={(on) => setAppearance({ theaterClock: on })}
	/>{/snippet}
{#snippet theaterClockSideSelect()}
	<Select.Root
		type="single"
		value={appearance.theaterClockSide}
		onValueChange={(v) => setAppearance({ theaterClockSide: v as 'left' | 'right' })}
	>
		<Select.Trigger class="w-44 shrink-0" aria-label={t('settings.themes.theater_clock_side')}>
			<span class="min-w-0 flex-1 truncate text-left">
				{appearance.theaterClockSide === 'left'
					? t('settings.themes.theater_clock_left')
					: t('settings.themes.theater_clock_right')}
			</span>
		</Select.Trigger>
		<Select.Content>
			<Select.Item value="left" label={t('settings.themes.theater_clock_left')}>
				{t('settings.themes.theater_clock_left')}
			</Select.Item>
			<Select.Item value="right" label={t('settings.themes.theater_clock_right')}>
				{t('settings.themes.theater_clock_right')}
			</Select.Item>
		</Select.Content>
	</Select.Root>
{/snippet}
{#snippet theaterClockFormatSelect()}
	<Select.Root
		type="single"
		value={appearance.theaterClockFormat}
		onValueChange={(v) => setAppearance({ theaterClockFormat: v as 'auto' | '12' | '24' })}
	>
		<Select.Trigger class="w-44 shrink-0" aria-label={t('settings.themes.theater_clock_format')}>
			<span class="min-w-0 flex-1 truncate text-left">
				{t(`settings.themes.theater_clock_format_${appearance.theaterClockFormat}`)}
			</span>
		</Select.Trigger>
		<Select.Content>
			{#each ['auto', '12', '24'] as const as f (f)}
				<Select.Item value={f} label={t(`settings.themes.theater_clock_format_${f}`)}>
					{t(`settings.themes.theater_clock_format_${f}`)}
				</Select.Item>
			{/each}
		</Select.Content>
	</Select.Root>
{/snippet}
{#snippet openPlayerSwitch()}<Switch
		checked={appearance.openPlayerOnPlay}
		onCheckedChange={(on) => setAppearance({ openPlayerOnPlay: on })}
	/>{/snippet}
{#snippet emptyClickSwitch()}<Switch
		checked={appearance.emptyClickTogglesPlayer}
		onCheckedChange={(on) => setAppearance({ emptyClickTogglesPlayer: on })}
	/>{/snippet}
