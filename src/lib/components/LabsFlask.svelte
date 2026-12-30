<script lang="ts">
	let { size = 24, showLabel = false }: { size?: number; showLabel?: boolean } = $props();
</script>

<span class="labs-flask">
	<svg
		width={size}
		height={size}
		viewBox="0 0 24 24"
		fill="none"
		aria-hidden="true"
		style="flex-shrink:0;"
	>
		<path
			d="M9 3h6v2h-1v4.2l4.8 8.3A2 2 0 0 1 17.07 20.5H6.93a2 2 0 0 1-1.73-3L10 9.2V5H9V3Zm2.7 7.1L7.3 17.8a.5.5 0 0 0 .43.75h8.54a.5.5 0 0 0 .43-.75l-4.4-7.7a1 1 0 0 1-.1-.45V5h-2.4v4.65c0 .16-.04.31-.1.45Z"
			fill="currentColor"
		/>
		<path d="M8.5 15.5h7l1.3 2.3H7.2l1.3-2.3Z" fill="currentColor" opacity="0.55" />
	</svg>
	{#if showLabel}
		<span style="font-weight:600; font-size:15px; color:#f3f3ee; letter-spacing:-0.01em;">
			Pomelli <span style="opacity:0.6; font-weight:400;">Open</span>
		</span>
	{/if}
</span>
