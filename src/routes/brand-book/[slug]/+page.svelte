<script lang="ts">
	import { page } from '$app/state';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import type { BrandBookRecord, BusinessProfile } from '$lib/shared/types';

	let book = $state<BrandBookRecord | null>(null);
	let biz = $state<BusinessProfile | null>(null);
	let loading = $state(true);

	$effect(() => {
		const slug = page.params.slug;
		(async () => {
			loading = true;
			try {
				const d = await pomelliGap.getBrandBook({ slug: slug ?? '' });
				book = d.brandBook;
				biz = d.business;
			} finally {
				loading = false;
			}
		})();
	});
</script>

{#if loading}
	<div style="min-height:100dvh; display:grid; place-items:center;"><span class="spinner"></span></div>
{:else if !book || !biz}
	<div style="min-height:100dvh; display:grid; place-items:center; text-align:center;">
		<div><h1 class="pomelli-heading">Brand Book not found</h1><a href="/brand-book" class="btn-pill btn-primary">Back</a></div>
	</div>
{:else}
	<div style="background:#fff; color:#111; min-height:100dvh;">
		<header style="min-height:420px; background:linear-gradient(135deg, {biz.colors[1]?.hex || '#181c04'}, {biz.colors[0]?.hex || '#34534d'}); color:#fff; display:flex; flex-direction:column; align-items:center; justify-content:center; text-align:center; padding:48px;">
			<h1 style="font-family:'{biz.fonts[0]?.family || 'Playfair Display'}', serif; font-size:56px; margin:0;">{biz.name}</h1>
			<p style="letter-spacing:0.3em; font-size:14px;">BRAND BOOK</p>
		</header>
		<main style="max-width:960px; margin:0 auto; padding:48px 24px; display:flex; flex-direction:column; gap:40px;">
			<section><h2>01 Brand Overview</h2><p>{biz.overview}</p><blockquote style="font-size:24px;">"{biz.tagline}"</blockquote></section>
			<section><h2>02. Brand Colors</h2><div style="display:flex; gap:16px; flex-wrap:wrap;">{#each biz.colors as c}<div style="width:120px;"><div style="height:80px; border-radius:12px; background:{c.hex};"></div><strong>{c.name}</strong><div style="font-size:12px;">{c.hex}</div></div>{/each}</div></section>
			<section><h2>03. Brand Voice</h2><p><strong>Values:</strong> {biz.brandValues.join(' · ')}</p><p><strong>Aesthetic:</strong> {biz.brandAesthetic.join(' · ')}</p><p><strong>Tone:</strong> {biz.toneOfVoice.join(' · ')}</p></section>
		</main>
	</div>
{/if}
