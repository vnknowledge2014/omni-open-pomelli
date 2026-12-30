<script lang="ts">
	import { page } from '$app/state';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import type { WebsiteVersionRecord } from '$lib/shared/types';

	let website = $state<WebsiteVersionRecord | null>(null);
	let loading = $state(true);

	$effect(() => {
		const slug = page.params.slug;
		const ver = page.url.searchParams.get('version');
		(async () => {
			loading = true;
			try {
				const d = await pomelliGap.listWebsites({
					slug: slug ?? '',
					version: ver ? Number(ver) : undefined
				});
				website = d.website ?? null;
			} finally {
				loading = false;
			}
		})();
	});
</script>

{#if loading}
	<div style="min-height:100dvh; display:grid; place-items:center;"><span class="spinner"></span></div>
{:else if !website}
	<div style="min-height:100dvh; display:grid; place-items:center; text-align:center;">
		<div><h1 class="pomelli-heading">Website not found</h1><a href="/website" class="btn-pill btn-primary">Back</a></div>
	</div>
{:else}
	<iframe
		title="Published website preview"
		sandbox="allow-same-origin"
		srcdoc={website.htmlContent}
		style="width:100vw; height:100dvh; border:none; display:block;"
	></iframe>
{/if}
