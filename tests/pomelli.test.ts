import { describe, it, expect } from 'vitest';
import {
	wcagContrastRatio,
	rgbToHslCmyk,
	pickAccessibleTextColor,
	computeLayoutGeometry
} from '../src/lib/wasm/engine';
import { PHOTOSHOOT_TEMPLATES, PHOTOSHOOT_CATEGORIES } from '../src/lib/shared/photoshoot-templates';
import {
	detectAiSlop,
	generateSrtSubtitles,
	generateVttSubtitles,
	generateFfmpegCommand,
	generateRemotionTsxSpec,
	AD_COMPLIANCE_RULES,
	INSTALLED_SKILL_PACKS
} from '../src/lib/shared/growth-skills';
import { GapClient } from '../src/lib/gap/sdk/client';
import { en } from '../src/lib/i18n/dictionaries/en';
import { vi } from '../src/lib/i18n/dictionaries/vi';
import { zh } from '../src/lib/i18n/dictionaries/zh';
import { ja } from '../src/lib/i18n/dictionaries/ja';
import { LOCALES } from '../src/lib/i18n/types';

describe('Pomelli Open — Shared Assets & WASM Engine', () => {
	it('exposes exact 43 photoshoot templates across 7 categories', () => {
		expect(PHOTOSHOOT_CATEGORIES).toHaveLength(7);
		expect(PHOTOSHOOT_TEMPLATES).toHaveLength(43);
		const ids = new Set(PHOTOSHOOT_TEMPLATES.map((t) => t.id));
		expect(ids.size).toBe(43);
	});

	it('includes all 4 growth/SEO/video/compliance skill packs and rules', () => {
		expect(INSTALLED_SKILL_PACKS).toHaveLength(4);
		expect(AD_COMPLIANCE_RULES.length).toBeGreaterThanOrEqual(10);
		const slop = detectAiSlop("In today's fast-paced world, unlock the power of this game-changer.");
		expect(slop.length).toBeGreaterThanOrEqual(3);
	});

	it('generates SRT, VTT, FFmpeg, and Remotion TSX exports', () => {
		const sb = {
			title: 'Launch Story',
			totalDurationSec: 8,
			musicMood: 'warm minimal',
			bpm: 96,
			scenes: [
				{
					index: 0,
					durationSec: 4,
					headline: 'First Harvest',
					caption: 'Stone-milled every morning.',
					imageUrl: '',
					cameraMotion: 'ken_burns' as const,
					bgColor: '#181c04',
					accentColor: '#c5d18c',
					transition: 'fade' as const
				},
				{
					index: 1,
					durationSec: 4,
					headline: 'Pure Craft',
					caption: 'No fillers.',
					imageUrl: '',
					cameraMotion: 'zoom_in' as const,
					bgColor: '#131314',
					accentColor: '#c5d18c',
					transition: 'slide' as const
				}
			]
		};
		expect(generateSrtSubtitles(sb)).toContain('00:00:00,000 --> 00:00:04,000');
		expect(generateVttSubtitles(sb)).toContain('WEBVTT');
		expect(generateFfmpegCommand(sb)).toContain('1080:1920');
		expect(generateRemotionTsxSpec(sb, 'Solstice')).toContain('AbsoluteFill');
	});

	it('computes WCAG contrast, CMYK/HSL color specs, and layout geometry via Rust WASM', async () => {
		const ratio = await wcagContrastRatio('#c5d18c', '#131314');
		expect(ratio).toBeGreaterThan(8);
		const cs = await rgbToHslCmyk('#c5d18c');
		expect(cs.hex.toLowerCase()).toBe('#c5d18c');
		expect(cs.cmyk.label).toContain('%');
		const ink = await pickAccessibleTextColor('#f5f4ef');
		expect(ink.toLowerCase()).toBe('#131314');
		const geom = await computeLayoutGeometry({
			canvasW: 1080,
			canvasH: 1920,
			headlineLen: 24,
			bodyLen: 60,
			hasCta: true,
			styleId: 0
		});
		expect(geom).toBeDefined();
	});

	it('maintains 100% i18n key parity across EN, VI, CN (zh), and JP (ja) including all 11 tour stops & 10 E2E stages', () => {
		expect(LOCALES.map((l) => l.short)).toEqual(['EN', 'VI', 'CN', 'JP']);
		const baseKeys = Object.keys(en).sort();
		for (const [code, dict] of [
			['vi', vi],
			['zh', zh],
			['ja', ja]
		] as const) {
			expect(Object.keys(dict).sort(), `key parity mismatch for ${code}`).toEqual(baseKeys);
			for (const k of baseKeys) {
				expect(dict[k as keyof typeof dict].trim().length, `empty key ${code}:${k}`).toBeGreaterThan(0);
			}
		}
		for (let i = 1; i <= 11; i++) {
			expect(en[`tour.s${i}.title` as keyof typeof en]).toBeTruthy();
			expect(vi[`tour.s${i}.title` as keyof typeof vi]).toBeTruthy();
			expect(zh[`tour.s${i}.title` as keyof typeof zh]).toBeTruthy();
			expect(ja[`tour.s${i}.title` as keyof typeof ja]).toBeTruthy();
		}
		for (let i = 1; i <= 10; i++) {
			expect(en[`demo.st${i}.title` as keyof typeof en]).toBeTruthy();
			expect(vi[`demo.st${i}.title` as keyof typeof vi]).toBeTruthy();
			expect(zh[`demo.st${i}.title` as keyof typeof zh]).toBeTruthy();
			expect(ja[`demo.st${i}.title` as keyof typeof ja]).toBeTruthy();
		}
	});
});

describe('Native GraphProtocol (GAP v2.2.0) Live Gateway', () => {
	const gapUrl = process.env.POMELLI_GAP_URL || '';

	it.skipIf(!gapUrl)('serves bootstrap, providers, MCP tools, A2A AgentCard, and AG-UI capabilities', async () => {
		const client = new GapClient({ baseUrl: gapUrl });
		const bootRes = await client.execute<{
			bootstrap: {
				providersJson: string;
				routesJson: string;
				gapStatus: { gapVersion: string; branchId: string; operationsCount: number };
			};
		}>(
			`{ bootstrap { providersJson routesJson gapStatus { gapVersion branchId operationsCount } } }`
		);
		expect(bootRes.errors).toBeUndefined();
		expect(bootRes.data?.bootstrap.gapStatus.gapVersion).toBe('2.2.0');
		expect(bootRes.data?.bootstrap.gapStatus.branchId).toBe('pomelli');
		const providers = JSON.parse(bootRes.data?.bootstrap.providersJson ?? '[]') as Array<{ id: string }>;
		expect(providers.length).toBeGreaterThanOrEqual(15);

		const tools = await client.listMcpTools();
		expect(tools.length).toBeGreaterThan(0);

		const card = await client.agentCard();
		expect(card.name.length).toBeGreaterThan(0);

		const aguiRes = await fetch(`${gapUrl}/ag-ui/capabilities`);
		expect(aguiRes.ok).toBe(true);
		const agui = (await aguiRes.json()) as { protocol: string; version: string };
		expect(agui.protocol).toBe('ag-ui');
	});

	it.skipIf(!gapUrl)('enforces deterministic compliance rules and IRREVERSIBLE approval gate', async () => {
		const client = new GapClient({ baseUrl: gapUrl });
		const bizList = await client.execute<{ businesses: Array<{ id: string }> }>(
			`{ businesses { id } }`
		);
		const bizId = bizList.data?.businesses[0]?.id;
		expect(bizId).toBeTruthy();

		const compRes = await client.execute<{ runAdCompliance: { ok: boolean; dataJson: string } }>(
			`mutation Check($bid: String!, $payload: String!) {
				runAdCompliance(businessId: $bid, payloadJson: $payload) { ok dataJson }
			}`,
			{
				bid: bizId,
				payload: JSON.stringify({
					scriptOrCopy: 'Miracle cure! Guaranteed income overnight! I personally used it.',
					platforms: ['TikTok Shop', 'Meta', 'YouTube'],
					category: 'supplements',
					usesAiVisuals: true,
					usesAiVoiceOrAvatar: true
				})
			}
		);
		expect(compRes.errors).toBeUndefined();
		const parsed = JSON.parse(compRes.data?.runAdCompliance.dataJson ?? '{}') as {
			compliance: { status: string; findings: Array<{ severity: string }> };
		};
		expect(parsed.compliance.status).toBe('BLOCK');
		expect(parsed.compliance.findings.some((f) => f.severity === 'BLOCK')).toBe(true);

		const purgeRes = await client.execute(
			`mutation { purgeBusiness(id: "nonexistent", approved: false) { ok } }`
		);
		expect(purgeRes.errors?.length).toBeGreaterThan(0);
	});
});
