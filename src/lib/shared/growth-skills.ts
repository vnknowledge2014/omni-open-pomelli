import type {
	CampaignFrameworkId,
	CaptionStyleId,
	MotionStyleId,
	VideoHookId,
	VideoStoryboard
} from './types';

/* ── 1. Anti-Slop / Unslop Detector (marketingskills + Illyism/seo-skills) ── */

export interface AntiSlopPattern {
	id: string;
	label: string;
	regex: RegExp;
}

export const ANTI_SLOP_PATTERNS: AntiSlopPattern[] = [
	{ id: 'not-x-its-y', label: "AI Contrast ('it's not X, it's Y')", regex: /\bit['’]?s\s+not\s+[^.,;!?]{2,40},\s*it['’]?s\b/gi },
	{ id: 'no-x-no-y-no-z', label: "AI Triple Negation ('no X, no Y, no Z')", regex: /\bno\s+[a-z]{2,18},\s*no\s+[a-z]{2,18},\s*(?:just|no)\s+[a-z]{2,18}/gi },
	{ id: 'fast-paced', label: "Cliché opener ('in today's fast-paced')", regex: /\bin\s+today['’]?s\s+(?:fast-paced|digital|modern|ever-changing)\b/gi },
	{ id: 'unlock-power', label: "Generic hype ('unlock the power of')", regex: /\bunlock\s+the\s+(?:power|potential|secret)\s+of\b/gi },
	{ id: 'game-changer', label: "Buzzword ('game-changer' / 'revolutionary')", regex: /\b(?:game[- ]changer|game[- ]changing|revolutionary|paradigm shift)\b/gi },
	{ id: 'delve', label: "AI tell ('delve' / 'tapestry' / 'symphony')", regex: /\b(?:delve|tapestry|testament to|beacon of|realm of|symphony of)\b/gi },
	{ id: 'seamlessly', label: "Overused adverb ('seamlessly' / 'effortlessly')", regex: /\b(?:seamlessly|effortlessly|unleash|elevate your|supercharge)\b/gi },
	{ id: 'look-no-further', label: "Sales cliché ('look no further')", regex: /\blook\s+no\s+further\b/gi },
	{ id: 'take-to-next-level', label: "Empty promise ('take … to the next level')", regex: /\btake\s+[^.!?]{2,30}\s+to\s+the\s+next\s+level\b/gi },
	{ id: 'moreover-furthermore', label: "Robotic transition ('moreover' / 'furthermore')", regex: /\b(?:moreover|furthermore|in conclusion|it is worth noting)\b/gi }
];

export function detectAiSlop(text: string): Array<{ label: string; snippet: string }> {
	if (!text) return [];
	const hits: Array<{ label: string; snippet: string }> = [];
	for (const p of ANTI_SLOP_PATTERNS) {
		p.regex.lastIndex = 0;
		const m = p.regex.exec(text);
		if (m) {
			hits.push({
				label: p.label,
				snippet: m[0].slice(0, 64)
			});
		}
	}
	return hits;
}

/* ── 2. Campaign Frameworks (coreyhaines31/marketingskills) ────────────── */

export interface CampaignFrameworkSpec {
	id: CampaignFrameworkId;
	label: string;
	shortLabel: string;
	source: string;
	summary: string;
	systemInstruction: string;
}

export const CAMPAIGN_FRAMEWORKS: CampaignFrameworkSpec[] = [
	{
		id: 'pomelli-standard',
		label: 'Pomelli Editorial Standard',
		shortLabel: 'Standard',
		source: 'Google Pomelli',
		summary: 'Balanced quiet-luxury storytelling aligned to Business DNA.',
		systemInstruction:
			'Write refined, brand-faithful editorial campaign copy balanced for awareness and engagement.'
	},
	{
		id: 'pas-conversion',
		label: 'PAS Conversion Copy',
		shortLabel: 'PAS Copy',
		source: 'coreyhaines31/marketingskills',
		summary: 'Problem → Agitate → Solve with concrete proof points & zero AI tells.',
		systemInstruction:
			'Apply the PAS (Problem, Agitate, Solve) conversion copywriting framework. Lead with a specific reader tension, make claims strictly supportable from brand context, avoid AI clichés like "it\'s not X, it\'s Y", "unlock the power", or "game-changer", and pair each headline with one clear CTA action.'
	},
	{
		id: 'ad-creative-testing',
		label: 'Ad Creative Testing Matrix',
		shortLabel: 'Ad Testing',
		source: 'coreyhaines31/marketingskills',
		summary: '4 genuinely distinct performance angles (Proof, Tension, Ritual, Offer).',
		systemInstruction:
			'Design each of the 4 creatives as a distinct performance-ad test angle: (1) Concrete proof/craft, (2) Customer pain/tension, (3) Lifestyle/ritual outcome, (4) Direct offer/urgency. Keep headlines punchy and scannable for paid social thumb-stop.'
	},
	{
		id: 'unslop-editorial',
		label: 'Unslop Human Editorial',
		shortLabel: 'Unslop',
		source: 'Illyism/seo-skills',
		summary: 'Direct, grounded, human voice stripping fluff & buzzwords.',
		systemInstruction:
			'Strictly apply Unslop SEO/editorial rules: short concrete nouns and verbs, zero fluff adjectives ("revolutionary", "seamless", "elevate", "unlock", "delve"), zero fake superlatives, authentic human rhythm.'
	}
];

export function getCampaignFramework(id?: string): CampaignFrameworkSpec {
	return CAMPAIGN_FRAMEWORKS.find((f) => f.id === id) ?? CAMPAIGN_FRAMEWORKS[0];
}

/* ── 3. Video Hooks, Captions & Motion Styles (vargHQ + awesome-video) ── */

export interface VideoHookSpec {
	id: VideoHookId;
	label: string;
	openingLineHint: string;
	beatNote: string;
}

export const VIDEO_HOOK_FORMULAS: VideoHookSpec[] = [
	{ id: 'pattern-interrupt', label: 'Pattern Interrupt', openingLineHint: 'Start with a sharp visual contrast or surprising detail in 0–1.5s.', beatNote: 'Fast opening cut + bold question' },
	{ id: 'visual-proof-2s', label: 'Visual Proof (0–2s)', openingLineHint: 'Show the finished product texture, pour, or result immediately.', beatNote: 'Immediate macro result shot' },
	{ id: 'problem-agitate-solve', label: 'Problem → Solve', openingLineHint: 'Name one concrete everyday annoyance, then show the calm fix.', beatNote: 'Tension beat → relief beat' },
	{ id: 'contrarian-truth', label: 'Contrarian Truth', openingLineHint: 'Challenge a common category myth using grounded facts.', beatNote: 'Myth callout → honest craft proof' },
	{ id: 'founder-pov', label: 'Founder / Maker POV', openingLineHint: 'Intimate behind-the-scenes observation from the studio bench.', beatNote: 'Warm handheld pacing + craft note' },
	{ id: 'unboxing-reveal', label: 'Unboxing Reveal', openingLineHint: 'Tactile packaging reveal leading to hero close-up.', beatNote: 'Texture first → hero reveal → CTA' }
];

export interface CaptionStyleSpec {
	id: CaptionStyleId;
	label: string;
	bg: string;
	fg: string;
	accent: string;
	border: string;
	fontWeight: number;
	uppercase: boolean;
	description: string;
}

export const VIDEO_CAPTION_STYLES: CaptionStyleSpec[] = [
	{
		id: 'clean-editorial',
		label: 'Clean Editorial',
		bg: 'rgba(18, 19, 20, 0.72)',
		fg: '#f6f6f1',
		accent: '#c5d18c',
		border: 'rgba(255, 255, 255, 0.14)',
		fontWeight: 500,
		uppercase: false,
		description: 'Calm WCAG 4.5:1 translucent plate for quiet-luxury brands.'
	},
	{
		id: 'kinetic-pop',
		label: 'Kinetic Pop',
		bg: 'rgba(24, 28, 4, 0.88)',
		fg: '#f8fae8',
		accent: '#d8ef78',
		border: 'rgba(197, 209, 140, 0.5)',
		fontWeight: 700,
		uppercase: true,
		description: 'High-energy Reels/TikTok word-focus contrast.'
	},
	{
		id: 'high-contrast-pill',
		label: 'High-Contrast Pill',
		bg: '#f5f5f0',
		fg: '#131314',
		accent: '#181c04',
		border: 'rgba(0, 0, 0, 0.12)',
		fontWeight: 600,
		uppercase: false,
		description: 'Solid ivory pill caption ensuring legibility on busy scenes.'
	},
	{
		id: 'minimal-lower-third',
		label: 'Minimal Lower-Third',
		bg: 'rgba(10, 10, 11, 0.56)',
		fg: '#ffffff',
		accent: '#c5d18c',
		border: 'rgba(197, 209, 140, 0.7)',
		fontWeight: 500,
		uppercase: false,
		description: 'Editorial left-accented subtitle rail.'
	}
];

export interface MotionStyleSpec {
	id: MotionStyleId;
	label: string;
	source: string;
	description: string;
	zoomStart: number;
	zoomEnd: number;
	letterbox: boolean;
}

export const VIDEO_MOTION_STYLES: MotionStyleSpec[] = [
	{ id: 'editorial-ken-burns', label: 'Editorial Ken Burns', source: 'Google Pomelli', description: 'Slow museum-grade drift and crossfade.', zoomStart: 1.0, zoomEnd: 1.09, letterbox: false },
	{ id: 'kinetic-type-manifesto', label: 'Kinetic Type Manifesto', source: 'vargHQ/kinetic-type-art', description: 'Bold expressive typography hits synchronized to beat.', zoomStart: 1.04, zoomEnd: 1.14, letterbox: false },
	{ id: 'split-screen-showcase', label: 'Split-Screen Showcase', source: 'vargHQ/model-split-screen', description: 'Structured detail + story juxtaposition framing.', zoomStart: 1.0, zoomEnd: 1.06, letterbox: false },
	{ id: 'spec-card-motion', label: 'Spec Card Motion', source: 'OpenMontage / Remotion', description: 'Product highlights with crisp technical spec bars.', zoomStart: 1.02, zoomEnd: 1.08, letterbox: false },
	{ id: 'filmic-letterbox', label: 'Filmic Letterbox', source: 'lemo-opuscar / cine', description: 'Warm cinema framing with subtle vignette and bars.', zoomStart: 1.03, zoomEnd: 1.1, letterbox: true }
];

/* ── 4. AI Ad Compliance Rulebook (vargHQ/skills/ai-ad-compliance-check) ─ */

export interface AdComplianceRule {
	id: string;
	platform: 'TikTok Shop' | 'Meta' | 'YouTube' | 'FTC (US)' | 'NY Law' | 'EU AI Act';
	source: string;
	severity: 'FIX' | 'BLOCK';
	title: string;
	regex?: RegExp;
	checkAiVoice?: boolean;
	checkAiVisuals?: boolean;
	categories?: string[];
	recommendation: string;
}

export const AD_COMPLIANCE_RULES: AdComplianceRule[] = [
	{
		id: 'ftc-medical-cure',
		platform: 'FTC (US)',
		source: 'FTC Health Products Compliance Guidance',
		severity: 'BLOCK',
		title: 'Unsubstantiated medical / cure claim',
		regex: /\b(?:cures?|treats?\s+(?:cancer|diabetes|depression|acne|eczema|disease)|clinically\s+proven\s+to\s+heal|100%\s+cure|miracle\s+cure)\b/i,
		recommendation: 'Remove disease/cure wording and describe observable cosmetic, sensory, or lifestyle benefits backed by evidence.'
	},
	{
		id: 'ftc-guaranteed-income',
		platform: 'FTC (US)',
		source: 'FTC Endorsement & Earnings Guides',
		severity: 'BLOCK',
		title: 'Guaranteed income or effortless wealth claim',
		regex: /\b(?:guaranteed\s+(?:income|profit|return|results?)|make\s+\$?\d+k?\s+overnight|get\s+rich\s+quick|risk[- ]free\s+profit)\b/i,
		recommendation: 'Drop guaranteed financial claims; cite realistic typical outcomes and verifiable timeframes.'
	},
	{
		id: 'ftc-fake-testimonial',
		platform: 'FTC (US)',
		source: 'FTC Rule on Fake Reviews & Testimonials (2024)',
		severity: 'BLOCK',
		title: 'AI persona claiming firsthand personal product use',
		regex: /\b(?:i\s+personally\s+used|changed\s+my\s+life\s+in\s+\d+\s+days|as\s+a\s+real\s+customer|my\s+doctor\s+told\s+me)\b/i,
		checkAiVoice: true,
		recommendation: 'Never script a synthetic avatar as a "real customer" claiming lived results. Use neutral product narration or disclosed real customer footage.'
	},
	{
		id: 'tiktok-price-urgency',
		platform: 'TikTok Shop',
		source: 'TikTok Shop Content Policy',
		severity: 'FIX',
		title: 'Hard-coded price or misleading countdown urgency',
		regex: /\b(?:\$\d+(?:\.\d{2})?\s+only\s+today|90%\s+off\s+right\s+now|last\s+chance\s+forever|fake\s+timer)\b/i,
		recommendation: 'Use TikTok Shop dynamic product cards for live pricing instead of burning static prices into video copy.'
	},
	{
		id: 'tiktok-before-after',
		platform: 'TikTok Shop',
		source: 'TikTok Shop AI Product Rules',
		severity: 'FIX',
		title: 'Exaggerated before/after or impossible transformation',
		regex: /\b(?:before\s*(?:and|&|\/)\s*after|instant(?:ly)?\s+(?:wrinkle|fat|weight)\s+gone|in\s+just\s+1\s+second\s+transformed)\b/i,
		checkAiVisuals: true,
		recommendation: 'Avoid synthetic before/after claims; show unaltered product usage, texture, and ingredients.'
	},
	{
		id: 'tiktok-superlative-absolute',
		platform: 'TikTok Shop',
		source: 'TikTok Ads Truthful Claims Policy',
		severity: 'FIX',
		title: 'Unsubstantiated absolute superlative',
		regex: /\b(?:#1\s+in\s+the\s+world|world['’]?s\s+best|zero\s+side\s+effects|guaranteed\s+100%)\b/i,
		recommendation: 'Replace absolutes with specific verifiable specs (origin, grade, roast date, ingredients, materials).'
	},
	{
		id: 'meta-personal-attributes',
		platform: 'Meta',
		source: 'Meta Advertising Standards (Personal Attributes)',
		severity: 'FIX',
		title: 'Calling out personal health/appearance flaws',
		regex: /\b(?:are\s+you\s+(?:fat|ugly|broke|bald|depressed)|hate\s+your\s+(?:skin|body|teeth))\b/i,
		recommendation: 'Shift focus from criticizing the viewer to positive outcome framing ("Designed for sensitive morning routines").'
	},
	{
		id: 'meta-regulated-disclaimer',
		platform: 'Meta',
		source: 'Meta Regulated Goods Guidance',
		severity: 'FIX',
		title: 'Regulated category requires substantiated proof',
		categories: ['supplements', 'medical', 'finance'],
		recommendation: 'Add standard category disclaimer and retain substantiation records before launching paid spend.'
	},
	{
		id: 'ny-synthetic-performer',
		platform: 'NY Law',
		source: 'NY Synthetic Performer Disclosure Law',
		severity: 'FIX',
		title: 'Synthetic performer / AI voice requires clear disclosure',
		checkAiVoice: true,
		recommendation: 'Enable the platform AI-generated disclosure toggle when realistic AI presenters or voices appear.'
	},
	{
		id: 'eu-ai-act-art50',
		platform: 'EU AI Act',
		source: 'EU AI Act Article 50 Transparency',
		severity: 'FIX',
		title: 'Synthetic audio/video disclosure required for EU audiences',
		checkAiVisuals: true,
		recommendation: 'Tag synthetic visuals with C2PA metadata or clear in-caption "Created with AI assistance" disclosure.'
	}
];

/* ── 5. Pure Subtitle, FFmpeg & Remotion Spec Exporters ───────────────── */

function formatSrtTime(totalSeconds: number): string {
	const ms = Math.max(0, Math.round(totalSeconds * 1000));
	const h = Math.floor(ms / 3600000);
	const m = Math.floor((ms % 3600000) / 60000);
	const s = Math.floor((ms % 60000) / 1000);
	const rem = ms % 1000;
	const pad = (n: number, len = 2) => String(n).padStart(len, '0');
	return `${pad(h)}:${pad(m)}:${pad(s)},${pad(rem, 3)}`;
}

function formatVttTime(totalSeconds: number): string {
	return formatSrtTime(totalSeconds).replace(',', '.');
}

export function generateSrtSubtitles(storyboard: VideoStoryboard): string {
	let cursor = 0;
	return storyboard.scenes
		.map((sc, idx) => {
			const start = cursor;
			const end = cursor + Math.max(1, sc.durationSec || 3);
			cursor = end;
			const text = [sc.headline, sc.caption].filter(Boolean).join('\n');
			return `${idx + 1}\n${formatSrtTime(start)} --> ${formatSrtTime(end)}\n${text}\n`;
		})
		.join('\n');
}

export function generateVttSubtitles(storyboard: VideoStoryboard): string {
	let cursor = 0;
	const cues = storyboard.scenes
		.map((sc) => {
			const start = cursor;
			const end = cursor + Math.max(1, sc.durationSec || 3);
			cursor = end;
			const text = [sc.headline, sc.caption].filter(Boolean).join('\n');
			return `${formatVttTime(start)} --> ${formatVttTime(end)}\n${text}`;
		})
		.join('\n\n');
	return `WEBVTT\n\n${cues}\n`;
}

export function generateFfmpegCommand(
	storyboard: VideoStoryboard,
	outputName = 'promo-final.mp4'
): string {
	const safeOut = outputName.replace(/[^a-zA-Z0-9._-]/g, '-');
	const totalDur = Math.max(4, Math.round(storyboard.totalDurationSec || 12));
	const inputs = storyboard.scenes
		.map((sc, i) => `-loop 1 -t ${Math.max(1, sc.durationSec)} -i scene_${i + 1}.png`)
		.join(' ');
	const filters = storyboard.scenes
		.map((sc, i) => {
			const frames = Math.max(30, Math.round(sc.durationSec * 30));
			return `[${i}:v]scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,zoompan=z='min(zoom+0.0012,1.12)':d=${frames}:s=1080x1920:fps=30,format=yuv420p[v${i}]`;
		})
		.join(';');
	const concatInputs = storyboard.scenes.map((_, i) => `[v${i}]`).join('');
	return [
		`# Short-form FFmpeg recipe (${totalDur}s @ 30fps, 1080x1920 9:16 + burned SRT)`,
		`ffmpeg -y ${inputs} \\`,
		`  -filter_complex "${filters};${concatInputs}concat=n=${storyboard.scenes.length}:v=1:a=0,subtitles=captions.srt:force_style='FontSize=18,PrimaryColour=&H00FFFFFF,OutlineColour=&H80131314,BorderStyle=3,MarginV=90'[vout]" \\`,
		`  -map "[vout]" -c:v libx264 -preset medium -crf 20 -movflags +faststart "${safeOut}"`
	].join('\n');
}

export function generateRemotionTsxSpec(
	storyboard: VideoStoryboard,
	brandName: string,
	motionStyle: MotionStyleId = 'editorial-ken-burns',
	captionStyle: CaptionStyleId = 'clean-editorial'
): string {
	const cap = VIDEO_CAPTION_STYLES.find((c) => c.id === captionStyle) ?? VIDEO_CAPTION_STYLES[0];
	const mot = VIDEO_MOTION_STYLES.find((m) => m.id === motionStyle) ?? VIDEO_MOTION_STYLES[0];
	const fps = 30;
	const scenesJson = JSON.stringify(
		storyboard.scenes.map((sc) => ({
			headline: sc.headline,
			caption: sc.caption,
			durationFrames: Math.max(30, Math.round(sc.durationSec * fps)),
			bgColor: sc.bgColor,
			accentColor: sc.accentColor
		})),
		null,
		2
	);
	return `// Generated by Pomelli Open — inspired by awesome-claude-video-skills & Remotion
import React from 'react';
import { AbsoluteFill, Sequence, interpolate, useCurrentFrame } from 'remotion';

const BRAND = ${JSON.stringify(brandName)};
const MOTION = ${JSON.stringify({ id: mot.id, zoomStart: mot.zoomStart, zoomEnd: mot.zoomEnd, letterbox: mot.letterbox })};
const CAPTION_STYLE = ${JSON.stringify({ bg: cap.bg, fg: cap.fg, accent: cap.accent, uppercase: cap.uppercase })};
const SCENES = ${scenesJson};

export const PromoVideo: React.FC = () => {
  let start = 0;
  return (
    <AbsoluteFill style={{ backgroundColor: '#131314', fontFamily: 'Playfair Display, serif' }}>
      {SCENES.map((scene, idx) => {
        const from = start;
        start += scene.durationFrames;
        return (
          <Sequence key={idx} from={from} durationInFrames={scene.durationFrames}>
            <SceneFrame scene={scene} />
          </Sequence>
        );
      })}
    </AbsoluteFill>
  );
};

const SceneFrame: React.FC<{ scene: (typeof SCENES)[number] }> = ({ scene }) => {
  const frame = useCurrentFrame();
  const scale = interpolate(frame, [0, scene.durationFrames], [MOTION.zoomStart, MOTION.zoomEnd]);
  const opacity = interpolate(frame, [0, 12, scene.durationFrames - 10, scene.durationFrames], [0, 1, 1, 0], { extrapolateRight: 'clamp' });
  return (
    <AbsoluteFill style={{ backgroundColor: scene.bgColor, transform: \`scale(\${scale})\`, opacity, justifyContent: 'flex-end', padding: 72 }}>
      <div style={{ fontSize: 22, letterSpacing: '0.12em', color: scene.accentColor, marginBottom: 16 }}>{BRAND.toUpperCase()}</div>
      <h1 style={{ fontSize: 64, fontStyle: 'italic', color: '#f5f5f0', margin: 0 }}>{scene.headline}</h1>
      <div style={{ marginTop: 28, padding: '14px 20px', borderRadius: 16, background: CAPTION_STYLE.bg, color: CAPTION_STYLE.fg, fontFamily: 'Inter, sans-serif', fontSize: 28, textTransform: CAPTION_STYLE.uppercase ? 'uppercase' : 'none' }}>
        {scene.caption}
      </div>
    </AbsoluteFill>
  );
};
`;
}

/* ── 6. Installed 4-Repo Skill Packs Catalog ──────────────────────────── */

export interface SkillPackCatalogEntry {
	id: string;
	repo: string;
	url: string;
	stars: string;
	category: 'Marketing & CRO' | 'SEO & GEO' | 'Video Ads & Compliance' | 'Code-First Video Toolkits';
	highlights: string[];
	integratedIn: Array<{ label: string; route: string }>;
	description: string;
}

export const INSTALLED_SKILL_PACKS: SkillPackCatalogEntry[] = [
	{
		id: 'marketingskills',
		repo: 'coreyhaines31/marketingskills',
		url: 'https://github.com/coreyhaines31/marketingskills',
		stars: '68.9k',
		category: 'Marketing & CRO',
		description: '53 conversion marketing skills covering PAS copywriting, ad-creative testing hypotheses, CRO audits, AI SEO, pricing & launches.',
		highlights: ['copywriting & anti-AI-tell filter', 'ad-creative testing matrix (Meta/Google/LinkedIn/TikTok)', 'CRO headline & CTA diagnostics', 'A/B test hypothesis generator', 'schema & SEO audit checklists'],
		integratedIn: [
			{ label: 'Campaigns Frameworks', route: '/campaigns' },
			{ label: 'CRO & Ad Copy Lab', route: '/growth' }
		]
	},
	{
		id: 'seo-skills',
		repo: 'Illyism/seo-skills',
		url: 'https://github.com/Illyism/seo-skills',
		stars: '2.7k',
		category: 'SEO & GEO',
		description: '32 technical/on-page SEO & GEO/AEO skills including Unslop SEO, AI Search citability, JSON-LD, and llms.txt optimization.',
		highlights: ['on-page & technical SEO audit', 'GEO / AI Search citability scoring', 'unslop-seo voice cleaner', 'JSON-LD Organization/Product/FAQ generator', 'llms.txt auto-synthesis'],
		integratedIn: [
			{ label: 'SEO & GEO Audit', route: '/growth' },
			{ label: 'Websites Auto-SEO', route: '/website' }
		]
	},
	{
		id: 'varghq-skills',
		repo: 'vargHQ/skills',
		url: 'https://github.com/vargHQ/skills',
		stars: '140+',
		category: 'Video Ads & Compliance',
		description: '83 AI video & ecommerce ad skills: product video hooks, WCAG caption styles, short-form FFmpeg recipes & 21-rule ad compliance.',
		highlights: ['6 product-video-hooks formulas', '4 WCAG 4.5:1 caption-styles presets', 'short-form FFmpeg CLI cookbook', 'ai-ad-compliance-check (TikTok Shop, Meta, FTC, NY, EU AI Act)', 'SRT / VTT accessible subtitle export'],
		integratedIn: [
			{ label: 'Promo Video Studio', route: '/video' },
			{ label: 'Ad Compliance Pre-Flight', route: '/growth' }
		]
	},
	{
		id: 'awesome-claude-video-skills',
		repo: 'zhuyansen/awesome-claude-video-skills',
		url: 'https://github.com/zhuyansen/awesome-claude-video-skills',
		stars: '4.4k',
		category: 'Code-First Video Toolkits',
		description: 'Security-graded index of 180 code-first video frameworks (Remotion, OpenMontage, Motion Graphics, Hyperframes, Lottie).',
		highlights: ['Remotion TSX composition generator', '5 code-first motion art directions', 'Canvas + WebAudio local WebM engine', 'FFmpeg H.264 vertical 1080×1920 pipeline', 'Curated Remotion & motion toolkit guide'],
		integratedIn: [
			{ label: 'Video Motion & Export', route: '/video' },
			{ label: 'Skill Packs Directory', route: '/growth' }
		]
	}
];
