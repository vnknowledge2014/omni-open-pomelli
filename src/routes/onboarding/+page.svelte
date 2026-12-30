<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import LabsFlask from '$lib/components/LabsFlask.svelte';
	import LocaleSwitcher from '$lib/components/LocaleSwitcher.svelte';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';

	type Step = 'consent' | 'welcome' | 'url' | 'generating';
	let step = $state<Step>('consent');
	let consentDialog = $state<HTMLDialogElement | null>(null);
	let manualDialog = $state<HTMLDialogElement | null>(null);

	let websiteUrl = $state('');
	let manualName = $state('');
	let manualIndustry = $state('');
	let manualDesc = $state('');
	let errorMsg = $state('');

	let stageIdx = $state(0);
	const stages = [
		'Analyzing your website',
		'Determining your visual aesthetic',
		'Summarizing your business'
	];

	onMount(() => {
		if (page.url.searchParams.get('step') === 'url') {
			step = 'url';
		} else {
			step = 'consent';
			consentDialog?.showModal();
		}
		return attachDialogLightDismiss(manualDialog);
	});

	function agreeConsent() {
		consentDialog?.close();
		step = 'welcome';
	}

	async function startGeneration(opts: { manual?: boolean } = {}) {
		errorMsg = '';
		if (!opts.manual && !websiteUrl.trim()) {
			errorMsg = 'Please enter a website URL or choose "No website yet?"';
			return;
		}
		if (opts.manual) manualDialog?.close();
		step = 'generating';
		stageIdx = 0;

		const timer1 = setInterval(() => {
			if (stageIdx < stages.length - 1) stageIdx++;
		}, 2400);

		try {
			const data = await pomelliGap.createBusiness(
				opts.manual
					? {
							manual: true,
							name: manualName.trim() || 'My Brand',
							industry: manualIndustry.trim() || 'Consumer Goods',
							description: manualDesc.trim()
						}
					: { url: websiteUrl.trim() }
			);
			stageIdx = stages.length - 1;
			await appState.refreshBusinesses();
			if (data.aiWarning) {
				appState.toast(`Generated with fallback (${data.aiWarning.slice(0, 60)})`);
			} else {
				appState.toast(`Generated via ${data.aiModelUsed || 'GAP native'}`);
			}
			goto('/review');
		} catch (err) {
			errorMsg = err instanceof Error ? err.message : String(err);
			step = 'url';
		} finally {
			clearInterval(timer1);
		}
	}

	const featureCards = [
		{
			num: 1,
			title: 'Build your Business Profile',
			desc: "Enter your website and we'll analyze your brand and business. No website yet? Our agent will help you build one.",
			visual: 'bdna'
		},
		{
			num: 2,
			title: 'Get Campaign ideas and assets',
			desc: 'Create tailored marketing ideas and high-quality creatives based on your unique Business Profile.',
			visual: 'campaigns'
		},
		{
			num: 3,
			title: 'Generate a Product Photoshoot',
			desc: 'Instantly create studio-quality product photos powered by your Business Profile and the latest AI models.',
			visual: 'photoshoot'
		},
		{
			num: 4,
			title: 'Make a Promo Video',
			desc: 'Generate engaging, on-brand videos that are marketing-ready for your business and products.',
			visual: 'video'
		},
		{
			num: 5,
			title: 'Create your Brand Book and Website',
			desc: 'Turn your Business Profile into a ready-to-share brand book and website. Edit anytime after you generate.',
			visual: 'book'
		}
	];
</script>

<div class="onb-shell">
	<header class="onb-header">
		{#if step === 'generating' || step === 'url'}
			<button
				type="button"
				class="btn-pill btn-ghost back-pill"
				onclick={() => (step = step === 'generating' ? 'url' : 'welcome')}
			>
				<span class="material-symbols-outlined" style="font-size:17px;">arrow_back</span>
				Back
			</button>
		{:else}
			<div></div>
		{/if}
		<div class="header-right" style="display:flex;align-items:center;gap:8px;">
			<LocaleSwitcher id="onb-locale-popover" compact />
			<button
				type="button"
				class="chip chip-lime provider-chip"
				onclick={() => (appState.providerHubOpen = true)}
			>
				<span class="material-symbols-outlined" style="font-size:14px;">hub</span>
				{appState.activeChatLabel}
			</button>
		</div>
	</header>

	<dialog bind:this={consentDialog} class="pomelli-dialog narrow" aria-labelledby="tok-title">
		<div class="consent-body">
			<h2 id="tok-title" class="consent-title">Things to Know</h2>
			<div class="consent-copy">
				<p>
					Pomelli Open runs locally on your machine with SQLite, native GraphProtocol (GAP v2.2.0), and Rust WASM. All brand data stays on your device.
				</p>
				<p>
					Active AI models route directly to your configured provider/gateway (default:
					<strong style="color:var(--pomelli-primary);">{appState.activeChatLabel}</strong> +
					System-1 <strong style="color:var(--pomelli-primary);">{appState.activeSystem1Label}</strong>).
				</p>
				<button
					type="button"
					class="consent-link"
					onclick={() => (appState.providerHubOpen = true)}
				>
					Configure AI providers &amp; gateways.
				</button>
			</div>
			<div class="dialog-actions">
				<button type="button" class="btn-pill btn-ghost" onclick={() => goto('/')}>Exit</button>
				<button type="button" class="btn-pill btn-primary" onclick={agreeConsent}>Agree &amp; continue</button>
			</div>
		</div>
	</dialog>

	<dialog bind:this={manualDialog} class="pomelli-dialog narrow" closedby="any" aria-labelledby="man-title">
		<div class="manual-body">
			<h2 id="man-title" class="pomelli-heading" style="font-size:24px;">Build Without a Website</h2>
			<p class="manual-sub">
				Tell Pomelli about your business and {appState.activeChatLabel} will craft your complete Business DNA.
			</p>
			<label class="field">
				<span>Business Name</span>
				<input class="pomelli-input" placeholder="e.g. Solstice Matcha Bar" bind:value={manualName} />
			</label>
			<label class="field">
				<span>Industry</span>
				<input class="pomelli-input" placeholder="e.g. Specialty Food & Beverage" bind:value={manualIndustry} />
			</label>
			<label class="field">
				<span>Describe your brand, audience &amp; offerings</span>
				<textarea class="pomelli-textarea" rows="3" placeholder="What do you sell and what makes your brand unmistakable?" bind:value={manualDesc}></textarea>
			</label>
			<div class="dialog-actions">
				<button type="button" class="btn-pill btn-ghost" onclick={() => manualDialog?.close()}>Cancel</button>
				<button type="button" class="btn-pill btn-primary" onclick={() => startGeneration({ manual: true })}>
					Generate Business Profile
				</button>
			</div>
		</div>
	</dialog>

	{#if step === 'welcome' || step === 'consent'}
		<main class="welcome-wrap">
			<LabsFlask size={36} />
			<h1 class="pomelli-heading welcome-title">Welcome to Pomelli</h1>
			<p class="welcome-sub">Generate free and on-brand marketing content with ease</p>

			<div class="feature-row">
				{#each featureCards as card}
					<article class="feat-card">
						<div class="feat-num">{card.num}</div>
						<h2>{card.title}</h2>
						<p>{card.desc}</p>
						<div class={['feat-visual', `vis-${card.visual}`]} aria-hidden="true">
							{#if card.visual === 'bdna'}
								<div class="mini-swatches">
									<span style="background:#c5d18c"></span>
									<span style="background:#34534d"></span>
									<span style="background:#e8c7a3"></span>
									<span style="background:#f6f6f3"></span>
								</div>
							{:else if card.visual === 'campaigns'}
								<div class="mini-bars">
									<span style="background:#c94d2f"></span>
									<span style="background:#e4a83b"></span>
									<span style="background:#2d5d4e"></span>
									<span style="background:#d9c8ae"></span>
								</div>
							{:else if card.visual === 'photoshoot'}
								<div class="mini-quad">
									<span style="background:#5a6b54"></span>
									<span style="background:#466980"></span>
									<span style="background:#8a5642"></span>
									<span style="background:#c5d18c"></span>
								</div>
							{:else if card.visual === 'video'}
								<div class="mini-film">
									<span></span><span></span><span></span><span></span>
								</div>
							{:else}
								<div class="mini-book">
									<div class="mini-book-title">Brand Book</div>
									<div class="mini-book-dots">
										<i style="background:#00a9e0"></i>
										<i style="background:#c5d18c"></i>
										<i style="background:#131314"></i>
									</div>
								</div>
							{/if}
						</div>
					</article>
				{/each}
			</div>

			<button type="button" class="btn-pill btn-primary start-btn" onclick={() => (step = 'url')}>
				Let's go!
			</button>
		</main>
	{:else if step === 'url'}
		<main class="center-wrap">
			<div class="glow-card">
				<h1 class="pomelli-heading url-title">Enter your website</h1>
				<p class="url-sub">We'll analyze your business and generate your Business Profile</p>
				<input
					class="pomelli-input url-input"
					type="text"
					placeholder="www.example.com"
					aria-label="Business website URL"
					bind:value={websiteUrl}
					onkeydown={(e) => {
						if (e.key === 'Enter' && websiteUrl.trim()) startGeneration();
					}}
				/>
				{#if errorMsg}
					<div class="err-msg" role="alert">{errorMsg}</div>
				{/if}
				<div class="url-actions">
					<button type="button" class="btn-pill btn-olive" onclick={() => manualDialog?.showModal()}>
						No website yet?
					</button>
					<button
						type="button"
						class="btn-pill btn-primary"
						disabled={!websiteUrl.trim()}
						onclick={() => startGeneration()}
					>
						Continue
					</button>
				</div>
			</div>
		</main>
	{:else}
		<main class="center-wrap">
			<div class="aura-card">
				<h1 class="pomelli-heading aura-title">
					Generating your<br />Business Profile
				</h1>
				<p class="aura-sub">
					We're researching and analyzing your business with {appState.activeChatLabel} &amp; System-1.
				</p>

				<div class="stage-pill">
					<span class="material-symbols-outlined" style="font-size:17px;">auto_awesome</span>
					{stages[stageIdx]}
				</div>

				<div class="preview-placeholder">
					<div class="preview-shimmer"></div>
					<span class="preview-label">
						{websiteUrl || manualName || 'Analyzing brand identity...'}
					</span>
				</div>

				<div class="url-chip">
					<span class="material-symbols-outlined" style="font-size:16px; color:var(--pomelli-primary);">link</span>
					<span>{websiteUrl || manualName}</span>
				</div>
			</div>

			<div class="gen-status">
				<span class="spinner"></span>
				<span>Extracting palette, typography, tone &amp; catalog...</span>
			</div>
		</main>
	{/if}
</div>

<style>
	.onb-shell {
		min-height: 100dvh;
		background: radial-gradient(circle at 50% 42%, rgba(114, 126, 62, 0.16), transparent 46%), #131314;
		display: flex;
		flex-direction: column;
	}
	.onb-header {
		height: 64px;
		padding: 0 24px;
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.back-pill {
		border: 1px solid rgba(197, 209, 140, 0.22);
		height: 38px;
	}
	.header-right {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.provider-chip {
		cursor: pointer;
	}
	.consent-body {
		padding: 32px 30px;
		display: flex;
		flex-direction: column;
		gap: 20px;
		text-align: center;
	}
	.consent-title {
		margin: 0;
		font-size: 22px;
		font-weight: 500;
	}
	.consent-copy {
		text-align: left;
		font-size: 14px;
		color: var(--pomelli-on-surface-variant);
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.consent-copy p {
		margin: 0;
	}
	.consent-link {
		background: none;
		border: none;
		padding: 0;
		text-align: left;
		color: var(--pomelli-primary);
		text-decoration: underline;
		cursor: pointer;
		font-size: 14px;
	}
	.manual-body {
		padding: 26px 28px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.manual-sub {
		margin: 0;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.dialog-actions {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
		margin-top: 6px;
	}
	.welcome-wrap {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 16px 28px 48px;
		text-align: center;
	}
	.welcome-title {
		font-size: clamp(38px, 5vw, 58px);
		margin-top: 12px;
	}
	.welcome-sub {
		color: var(--pomelli-on-surface-variant);
		margin: 8px 0 36px;
		font-size: 16px;
	}
	.start-btn {
		height: 46px;
		padding: 0 36px;
		margin-top: 34px;
	}
	.feature-row {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 14px;
		width: 100%;
		max-width: 1220px;
	}
	@media (max-width: 1040px) {
		.feature-row {
			grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
		}
	}
	.feat-card {
		background: #0d0e0f;
		border: 1px solid rgba(197, 209, 140, 0.18);
		border-radius: 24px;
		padding: 20px 18px 18px;
		text-align: left;
		display: flex;
		flex-direction: column;
		gap: 10px;
		transition: border-color 0.18s ease, transform 0.18s ease;
	}
	.feat-card:hover {
		border-color: rgba(197, 209, 140, 0.55);
		transform: translateY(-2px);
	}
	.feat-num {
		font-size: 32px;
		color: var(--pomelli-primary);
		font-weight: 400;
		line-height: 1;
	}
	.feat-card h2 {
		margin: 4px 0 0;
		font-size: 16px;
		font-weight: 500;
		color: #f3f3ee;
		line-height: 1.25;
	}
	.feat-card p {
		margin: 0;
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.45;
		flex: 1;
	}
	.feat-visual {
		margin-top: 12px;
		height: 108px;
		border-radius: 16px;
		background: radial-gradient(circle at 50% 60%, rgba(197, 209, 140, 0.25), #1c1d1e 80%);
		display: grid;
		place-items: center;
		padding: 12px;
	}
	.mini-swatches {
		display: flex;
		gap: 8px;
	}
	.mini-swatches span {
		width: 24px;
		height: 24px;
		border-radius: 50%;
	}
	.mini-bars {
		display: flex;
		gap: 6px;
		width: 100%;
		height: 58px;
	}
	.mini-bars span {
		flex: 1;
		border-radius: 8px;
	}
	.mini-quad {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 6px;
		width: 84px;
		height: 68px;
	}
	.mini-quad span {
		border-radius: 8px;
	}
	.mini-film {
		display: flex;
		gap: 6px;
		width: 100%;
		height: 52px;
	}
	.mini-film span {
		flex: 1;
		border-radius: 6px;
		background: linear-gradient(180deg, #4b5426, #242615);
	}
	.mini-book {
		background: #f5f5f2;
		border-radius: 10px;
		padding: 10px 14px;
		width: 100%;
		display: flex;
		flex-direction: column;
		align-items: center;
	}
	.mini-book-title {
		font-family: var(--font-display);
		font-style: italic;
		font-size: 16px;
		color: #8f222c;
	}
	.mini-book-dots {
		display: flex;
		gap: 4px;
		margin-top: 6px;
	}
	.mini-book-dots i {
		display: inline-block;
		width: 14px;
		height: 14px;
		border-radius: 50%;
	}
	.center-wrap {
		flex: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		padding: 24px;
	}
	.glow-card {
		width: min(100%, 480px);
		background: #1f2022;
		border: 1px solid rgba(197, 209, 140, 0.38);
		border-radius: 26px;
		padding: 36px 32px;
		box-shadow: 0 0 60px -10px rgba(197, 209, 140, 0.28);
	}
	.url-title {
		font-size: 38px;
		text-align: center;
	}
	.url-sub {
		margin: 8px 0 24px;
		color: var(--pomelli-on-surface-variant);
		font-size: 14.5px;
		text-align: center;
	}
	.url-input {
		height: 52px;
		font-size: 16px;
		border-radius: 14px;
	}
	.err-msg {
		color: #ff8f8f;
		font-size: 12.5px;
		margin-top: 10px;
	}
	.url-actions {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
		margin-top: 18px;
	}
	.aura-card {
		width: min(100%, 480px);
		background: #232426;
		border: 1px solid rgba(197, 209, 140, 0.28);
		border-radius: 28px;
		padding: 36px 28px;
		display: flex;
		flex-direction: column;
		align-items: center;
		box-shadow: -12px 0 48px -18px rgba(197, 209, 140, 0.42), 12px 0 48px -18px rgba(197, 209, 140, 0.16);
	}
	.aura-title {
		font-size: 38px;
		text-align: center;
		line-height: 1.12;
	}
	.aura-sub {
		margin: 12px 0 22px;
		color: var(--pomelli-on-surface-variant);
		text-align: center;
		font-size: 14px;
	}
	.stage-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 9px 18px;
		border-radius: 999px;
		background: var(--pomelli-primary);
		color: #181c04;
		font-weight: 600;
		font-size: 13.5px;
		margin-bottom: 20px;
	}
	.preview-placeholder {
		position: relative;
		width: 100%;
		height: 180px;
		border-radius: 18px;
		background: #171819;
		border: 1px solid rgba(255, 255, 255, 0.08);
		display: grid;
		place-items: center;
		overflow: hidden;
		padding: 16px;
		text-align: center;
	}
	.preview-label {
		position: relative;
		z-index: 2;
		font-family: var(--font-display);
		font-style: italic;
		font-size: 22px;
		color: #f3f3ee;
	}
	.preview-shimmer {
		position: absolute;
		inset: 0;
		background: linear-gradient(120deg, transparent 20%, rgba(197, 209, 140, 0.18) 50%, transparent 80%);
		animation: shimmer 2s ease-in-out infinite;
	}
	@keyframes shimmer {
		from {
			transform: translateX(-100%);
		}
		to {
			transform: translateX(100%);
		}
	}
	.url-chip {
		margin-top: 18px;
		display: inline-flex;
		align-items: center;
		gap: 8px;
		background: #18191a;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 14px;
		padding: 10px 18px;
		color: var(--pomelli-primary);
		font-weight: 500;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.gen-status {
		display: flex;
		align-items: center;
		gap: 10px;
		margin-top: 22px;
		color: var(--pomelli-primary);
		font-size: 13.5px;
	}
	.field {
		display: flex;
		flex-direction: column;
		gap: 5px;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
</style>
