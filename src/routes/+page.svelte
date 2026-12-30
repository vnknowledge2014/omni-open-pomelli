<script lang="ts">
	import { goto } from '$app/navigation';
	import LabsFlask from '$lib/components/LabsFlask.svelte';
	import LocaleSwitcher from '$lib/components/LocaleSwitcher.svelte';
	import { appState } from '$lib/client/state.svelte';
	import { tour } from '$lib/client/tour.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { LANDING_COLLAGE_IMAGES } from '$lib/shared/showcase-media';

	function start() {
		if (appState.activeBusiness) {
			goto('/campaigns');
		} else {
			goto('/onboarding');
		}
	}
</script>

<div class="landing">
	<!-- Inline SVG clip-path for authentic 4-lobe Google Pomelli clover mask -->
	<svg width="0" height="0" style="position:absolute;" aria-hidden="true">
		<defs>
			<clipPath id="pomelli-clover-mask" clipPathUnits="objectBoundingBox">
				<path
					d="M0.5,0.06 C0.67,0.06 0.78,0.04 0.87,0.13 C0.96,0.22 0.94,0.33 0.94,0.5 C0.94,0.67 0.96,0.78 0.87,0.87 C0.78,0.96 0.67,0.94 0.5,0.94 C0.33,0.94 0.22,0.96 0.13,0.87 C0.04,0.78 0.06,0.67 0.06,0.5 C0.06,0.33 0.04,0.22 0.13,0.13 C0.22,0.04 0.33,0.06 0.5,0.06 Z"
				/>
			</clipPath>
		</defs>
	</svg>

	<header class="landing-header">
		<a href="/" class="labs-badge">
			<LabsFlask size={21} />
			<span>Google Labs · <strong>Pomelli Open</strong></span>
		</a>
		<div class="header-actions">
			<LocaleSwitcher id="landing-locale-popover" compact />
			<button
				type="button"
				class="header-pill"
				onclick={() => {
					appState.providerHubTab = 'routing';
					appState.providerHubOpen = true;
				}}
			>
				<span class="header-dot" aria-hidden="true"></span>
				{appState.activeChatLabel}
			</button>
			<button
				type="button"
				class="header-pill"
				onclick={() => {
					appState.reaModalTab = 'parity';
					appState.reaModalOpen = true;
				}}
			>
				<span class="material-symbols-outlined" style="font-size:14px;">fact_check</span>
				{t('landing.rea')}
			</button>
		</div>
	</header>

	<section class="hero">
		<!-- Left Floating Brand DNA Collage (real editorial photography + organic masks) -->
		<div class="collage" aria-hidden="true">
			<div class="swatch-card float-slow">
				<div class="swatches">
					<span style="background:#34534d"><i>#34534d</i></span>
					<span style="background:#80979a"><i>#80979a</i></span>
					<span style="background:#e8c7a3"><i>#e8c7a3</i></span>
				</div>
			</div>

			<div class="mini-orb float-alt">
				<img src={LANDING_COLLAGE_IMAGES.studio} alt="" />
			</div>

			<div class="blob-frame blob-skincare float-med">
				<img src={LANDING_COLLAGE_IMAGES.skincare} alt="" />
			</div>

			<div class="tone-card float-slow">
				<span>Inspiring</span>
				<span>Confident</span>
				<span>Thoughtful</span>
				<span>Authentic</span>
			</div>

			<!-- Right Floating Brand DNA Collage -->
			<div class="type-card float-med">
				<div class="aa">Aa</div>
				<div class="font-name">Playfair Headline</div>
			</div>

			<div class="circle-frame circle-crafted float-slow">
				<img src={LANDING_COLLAGE_IMAGES.crafted} alt="" />
			</div>

			<div class="circle-frame circle-studio float-alt">
				<img src={LANDING_COLLAGE_IMAGES.studio} alt="" />
			</div>

			<div class="clover-shadow float-med">
				<div class="clover-frame">
					<img src={LANDING_COLLAGE_IMAGES.clover} alt="" />
					<div class="clover-vignette"></div>
				</div>
			</div>
		</div>

		<div class="hero-center">
			<h1 class="hero-title">Pomelli</h1>
			<p class="hero-sub">{t('landing.sub')}</p>
			<div class="hero-cta-stack">
				<div style="display:flex;gap:12px;flex-wrap:wrap;justify-content:center;">
					<button type="button" class="btn-pill btn-primary cta-hero" onclick={start}>
						{t('landing.cta')}
					</button>
					<button type="button" class="btn-pill btn-olive cta-hero" onclick={() => tour.openHub('demo')}>
						<span class="material-symbols-outlined" style="font-size:18px;">school</span>
						{t('landing.tourCta')}
					</button>
				</div>
				<div class="hero-meta">
					Ollama · Anthropic · Google · OpenAI · DeepSeek · MiniMax · GLM · 9Router · LiteLLM · OpenRouter · System-1
				</div>
			</div>
		</div>
	</section>

	<section class="showcase">
		<div class="showcase-frame">
			<div class="showcase-pill">
				<span class="material-symbols-outlined" style="font-size:15px; color:var(--pomelli-primary);">bolt</span>
				Svelte 5 · Effect-TS · Rust WASM (38 KB) · SQLite · System-1 ({appState.activeSystem1Label})
			</div>
			<div class="showcase-grid">
				<div class="sc-card">
					<span class="num">01</span>
					<h3>Business DNA</h3>
					<p>Crawl any URL to extract palette, typography, tone, values, catalog &amp; brand assets automatically.</p>
				</div>
				<div class="sc-card">
					<span class="num">02</span>
					<h3>Campaigns</h3>
					<p>Generate tailored briefs &amp; multi-aspect social creatives with live WASM Fix Layout &amp; System-1 QA.</p>
				</div>
				<div class="sc-card">
					<span class="num">03</span>
					<h3>Photoshoot</h3>
					<p>43 studio templates across 7 categories powered by real Rust WASM pixel-filter pipelines.</p>
				</div>
				<div class="sc-card">
					<span class="num">04</span>
					<h3>Promo Video</h3>
					<p>Animation, Narrative, Demo &amp; Supercut storyboards exported to real downloadable WebM videos.</p>
				</div>
				<div class="sc-card">
					<span class="num">05</span>
					<h3>Brand Book &amp; Site</h3>
					<p>Publish 5-section Brand Books (Hex/RGB/CMYK/HSL) &amp; prompt-editable responsive websites.</p>
				</div>
			</div>
		</div>
	</section>

	<footer class="landing-footer">
		<div class="footer-brand">Pomelli Open</div>
		<div class="footer-links">
			<button type="button" onclick={() => (appState.providerHubOpen = true)}>AI Providers &amp; Gateways</button>
			<button type="button" onclick={() => (appState.reaModalOpen = true)}>REA Evidence Ledger</button>
			<a href="/onboarding">Start Onboarding</a>
		</div>
	</footer>
</div>

<style>
	.landing {
		background:
			radial-gradient(ellipse 80% 60% at 50% 42%, rgba(197, 209, 140, 0.08) 0%, transparent 72%),
			var(--pomelli-landing-bg);
		min-height: 100dvh;
		overflow-x: hidden;
		position: relative;
	}
	.landing-header {
		position: fixed;
		inset: 0 0 auto 0;
		height: 68px;
		padding: 0 28px;
		display: flex;
		align-items: center;
		justify-content: space-between;
		z-index: 20;
	}
	.labs-badge {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 7px 14px;
		border-radius: 999px;
		background: rgba(24, 28, 4, 0.62);
		border: 1px solid rgba(255, 255, 255, 0.08);
		backdrop-filter: blur(12px);
		font-size: 13.5px;
		color: #f3f3ee;
	}
	.header-actions {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.header-pill {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 32px;
		padding: 0 13px;
		border-radius: 999px;
		background: rgba(24, 28, 4, 0.62);
		border: 1px solid rgba(255, 255, 255, 0.12);
		backdrop-filter: blur(12px);
		color: #d7dacb;
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
	}
	.header-pill:hover {
		background: rgba(42, 46, 20, 0.85);
		border-color: rgba(197, 209, 140, 0.35);
		color: #f3f3ee;
	}
	.header-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--pomelli-primary);
		flex-shrink: 0;
	}

	.hero {
		position: relative;
		min-height: 100dvh;
		display: grid;
		place-items: center;
		padding: 88px 24px 64px;
	}
	.hero-center {
		position: relative;
		z-index: 5;
		text-align: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 18px;
	}
	.hero-title {
		font-family: var(--font-display);
		font-style: italic;
		font-weight: 500;
		font-size: clamp(78px, 13.5vw, 168px);
		line-height: 0.92;
		letter-spacing: -0.055em;
		color: #eceee3;
		margin: 0;
		text-shadow: 0 24px 80px rgba(0, 0, 0, 0.45);
	}
	.hero-sub {
		max-width: 390px;
		font-size: 17px;
		line-height: 1.45;
		color: #d7dacb;
		margin: 0;
	}
	.hero-cta-stack {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 14px;
	}
	.cta-hero {
		height: 48px;
		padding: 0 34px;
		font-size: 14.5px;
		margin-top: 20px;
		box-shadow: 0 12px 36px rgba(197, 209, 140, 0.16);
	}
	.hero-meta {
		max-width: 560px;
		font-size: 11.5px;
		color: rgba(215, 218, 203, 0.58);
		letter-spacing: 0.02em;
	}

	/* Floating organic-masked editorial photography collage */
	.collage {
		position: absolute;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
	}
	.swatch-card {
		position: absolute;
		top: 30%;
		left: 4.5%;
		transform: rotate(8deg);
		background: rgba(34, 35, 37, 0.88);
		backdrop-filter: blur(12px);
		border-radius: 18px;
		padding: 18px 20px 30px;
		border: 1px solid rgba(255, 255, 255, 0.1);
		box-shadow: 0 24px 60px rgba(0, 0, 0, 0.48);
	}
	.swatches {
		display: flex;
		gap: 14px;
	}
	.swatches span {
		width: 46px;
		height: 46px;
		border-radius: 50%;
		display: flex;
		align-items: flex-end;
		justify-content: center;
		position: relative;
		box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.18);
	}
	.swatches i {
		font-style: normal;
		font-family: var(--font-mono);
		font-size: 9.5px;
		color: #c4c7c5;
		position: absolute;
		bottom: -18px;
	}
	.mini-orb {
		position: absolute;
		top: 13%;
		left: 14%;
		width: 86px;
		height: 86px;
		border-radius: 50%;
		overflow: hidden;
		border: 2px solid rgba(233, 235, 225, 0.2);
		box-shadow: 0 16px 38px rgba(0, 0, 0, 0.48);
		background: #222325;
	}
	.mini-orb img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.blob-frame {
		position: absolute;
		bottom: 22%;
		left: 7%;
		width: 162px;
		height: 152px;
		border-radius: 44% 56% 52% 48% / 48% 42% 58% 52%;
		overflow: hidden;
		border: 2px solid rgba(233, 235, 225, 0.18);
		box-shadow: 0 22px 54px rgba(0, 0, 0, 0.5);
		background: #222325;
	}
	.blob-frame img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.tone-card {
		position: absolute;
		bottom: 6%;
		left: 17%;
		transform: rotate(-14deg);
		background: rgba(34, 35, 37, 0.88);
		backdrop-filter: blur(12px);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 16px;
		padding: 13px;
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 7px;
		box-shadow: 0 20px 52px rgba(0, 0, 0, 0.46);
	}
	.tone-card span {
		padding: 5px 11px;
		border-radius: 999px;
		border: 1px solid rgba(255, 255, 255, 0.16);
		font-size: 11px;
		color: #e3e3e3;
		text-align: center;
	}
	.type-card {
		position: absolute;
		top: 11%;
		right: 9%;
		transform: rotate(14deg);
		background: rgba(34, 35, 37, 0.88);
		backdrop-filter: blur(12px);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 20px;
		padding: 20px 30px;
		text-align: center;
		box-shadow: 0 24px 60px rgba(0, 0, 0, 0.48);
	}
	.type-card .aa {
		font-family: var(--font-display);
		font-style: italic;
		font-size: 42px;
		color: var(--pomelli-primary);
		line-height: 1;
	}
	.type-card .font-name {
		font-size: 11px;
		color: #c9ccc5;
		margin-top: 8px;
		letter-spacing: 0.02em;
	}
	.circle-frame {
		position: absolute;
		border-radius: 50%;
		overflow: hidden;
		border: 2px solid rgba(233, 235, 225, 0.18);
		box-shadow: 0 24px 60px rgba(0, 0, 0, 0.52);
		background: #222325;
	}
	.circle-frame img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.circle-crafted {
		top: -3%;
		right: 35%;
		width: 176px;
		height: 176px;
	}
	.circle-studio {
		top: 37%;
		right: -2.5%;
		width: 198px;
		height: 198px;
	}
	.clover-shadow {
		position: absolute;
		bottom: 4%;
		right: 17%;
		width: 186px;
		height: 186px;
		filter: drop-shadow(0 24px 42px rgba(0, 0, 0, 0.55));
	}
	.clover-frame {
		width: 100%;
		height: 100%;
		position: relative;
		clip-path: url(#pomelli-clover-mask);
		background: #222325;
	}
	.clover-frame img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.clover-vignette {
		position: absolute;
		inset: 0;
		box-shadow: inset 0 0 0 2px rgba(233, 235, 225, 0.22);
		background: radial-gradient(circle at 30% 28%, rgba(255, 255, 255, 0.08), rgba(0, 0, 0, 0.18) 80%);
	}

	@keyframes float-slow {
		0%,
		100% {
			translate: 0 0;
		}
		50% {
			translate: 0 -10px;
		}
	}
	@keyframes float-med {
		0%,
		100% {
			translate: 0 0;
		}
		50% {
			translate: 4px -14px;
		}
	}
	@keyframes float-alt {
		0%,
		100% {
			translate: 0 0;
		}
		50% {
			translate: -6px 10px;
		}
	}
	.float-slow {
		animation: float-slow 8s ease-in-out infinite;
	}
	.float-med {
		animation: float-med 7s ease-in-out infinite;
	}
	.float-alt {
		animation: float-alt 9s ease-in-out infinite;
	}

	.showcase {
		padding: 28px 24px 80px;
		display: flex;
		justify-content: center;
	}
	.showcase-frame {
		max-width: 1120px;
		width: 100%;
		background: var(--pomelli-bg);
		border: 1px solid var(--pomelli-border-subtle);
		border-radius: 28px;
		padding: 36px;
		box-shadow: 0 24px 80px rgba(0, 0, 0, 0.45);
	}
	.showcase-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 6px 14px;
		border-radius: 999px;
		background: rgba(197, 209, 140, 0.09);
		border: 1px solid rgba(197, 209, 140, 0.18);
		color: #dbe3b0;
		font-size: 12.5px;
		margin-bottom: 24px;
	}
	.showcase-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(192px, 1fr));
		gap: 14px;
	}
	.sc-card {
		background: var(--pomelli-surface);
		border: 1px solid var(--pomelli-border-subtle);
		border-radius: 20px;
		padding: 20px;
		transition: border-color 0.16s ease, background-color 0.16s ease;
	}
	.sc-card:hover {
		border-color: rgba(197, 209, 140, 0.25);
		background: var(--pomelli-surface-card);
	}
	.sc-card .num {
		display: inline-block;
		font-family: var(--font-mono);
		font-size: 12px;
		color: var(--pomelli-primary);
		margin-bottom: 12px;
		opacity: 0.9;
	}
	.sc-card h3 {
		margin: 0 0 8px;
		font-size: 16px;
		color: #f3f3ee;
	}
	.sc-card p {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.5;
		color: var(--pomelli-on-surface-variant);
	}
	.landing-footer {
		padding: 36px 24px 60px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 16px;
	}
	.footer-brand {
		font-family: var(--font-display);
		font-style: italic;
		font-size: 24px;
		color: #c9ccb9;
	}
	.footer-links {
		display: flex;
		gap: 24px;
		flex-wrap: wrap;
	}
	.footer-links button,
	.footer-links a {
		background: none;
		border: none;
		color: rgba(215, 218, 203, 0.72);
		font-size: 13px;
		cursor: pointer;
	}
	.footer-links button:hover,
	.footer-links a:hover {
		color: #f3f3ee;
	}
	@media (max-width: 960px) {
		.swatch-card,
		.type-card,
		.tone-card,
		.mini-orb {
			display: none;
		}
		.blob-skincare {
			width: 118px;
			height: 110px;
			left: 3%;
			bottom: 12%;
		}
		.circle-crafted {
			width: 118px;
			height: 118px;
			right: 8%;
			top: 9%;
		}
		.circle-studio {
			display: none;
		}
		.clover-shadow {
			width: 122px;
			height: 122px;
			right: 4%;
			bottom: 8%;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.float-slow,
		.float-med,
		.float-alt {
			animation: none;
		}
	}
</style>
