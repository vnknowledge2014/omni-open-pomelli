import {
	applyPhotoshootFilter,
	computeLayoutGeometry,
	parseHexRgb,
	type LayoutGeometry
} from '$lib/wasm/engine';
import {
	EDITORIAL_DEFAULTS,
	getPhotoshootTemplateVisual
} from '$lib/shared/showcase-media';
import type {
	CampaignCreative,
	CaptionStyleId,
	MotionStyleId,
	VideoStoryboard
} from '$lib/shared/types';
import { getAspectRatioSpec } from '$lib/shared/types';
import { VIDEO_CAPTION_STYLES, VIDEO_MOTION_STYLES } from '$lib/shared/growth-skills';

function loadImageSafe(url: string): Promise<HTMLImageElement | null> {
	if (!url) return Promise.resolve(null);
	return new Promise((resolve) => {
		const img = new Image();
		img.crossOrigin = 'anonymous';
		const timer = setTimeout(() => resolve(null), 5000);
		img.onload = () => {
			clearTimeout(timer);
			resolve(img);
		};
		img.onerror = () => {
			clearTimeout(timer);
			resolve(null);
		};
		img.src = url;
	});
}

function drawCover(
	ctx: CanvasRenderingContext2D,
	img: HTMLImageElement,
	x: number,
	y: number,
	w: number,
	h: number
) {
	const ir = img.naturalWidth / Math.max(1, img.naturalHeight);
	const br = w / Math.max(1, h);
	let sx = 0,
		sy = 0,
		sw = img.naturalWidth,
		sh = img.naturalHeight;
	if (ir > br) {
		sw = img.naturalHeight * br;
		sx = (img.naturalWidth - sw) / 2;
	} else {
		sh = img.naturalWidth / br;
		sy = (img.naturalHeight - sh) / 2;
	}
	ctx.drawImage(img, sx, sy, sw, sh, x, y, w, h);
}

function wrapText(
	ctx: CanvasRenderingContext2D,
	text: string,
	x: number,
	y: number,
	maxWidth: number,
	lineHeight: number,
	maxLines = 4
) {
	const words = text.trim().split(/\s+/).filter(Boolean);
	let line = '';
	let lines = 0;
	for (let i = 0; i < words.length; i++) {
		const test = line ? `${line} ${words[i]}` : words[i];
		if (ctx.measureText(test).width > maxWidth && line) {
			ctx.fillText(line, x, y + lines * lineHeight);
			line = words[i];
			lines++;
			if (lines >= maxLines - 1) break;
		} else {
			line = test;
		}
	}
	if (line && lines < maxLines) {
		ctx.fillText(line, x, y + lines * lineHeight);
	}
}

function pickInkOnBg(hex: string): string {
	const [r, g, b] = parseHexRgb(hex);
	const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
	return lum > 0.58 ? '#151715' : '#f5f5f0';
}

/**
 * Draws a sculpted, 3D-shaded apothecary frosted-glass bottle with metallic collar,
 * specular light rims, grounded ambient contact shadow, and crisp brand label.
 * Used as a fallback only if neither a user product photo nor a template scene photo loads.
 */
function drawSculpturalProduct(
	ctx: CanvasRenderingContext2D,
	width: number,
	height: number,
	productTitle: string,
	accentColor: string
) {
	const cx = width * 0.5;
	const bottleW = width * 0.34;
	const bottleH = height * 0.36;
	const bx = cx - bottleW / 2;
	const by = height * 0.36;
	const bottomY = by + bottleH;

	// Multi-layered grounded ambient contact shadow
	const ambient = ctx.createRadialGradient(
		cx,
		bottomY + height * 0.015,
		bottleW * 0.1,
		cx,
		bottomY + height * 0.018,
		bottleW * 0.95
	);
	ambient.addColorStop(0, 'rgba(0, 0, 0, 0.52)');
	ambient.addColorStop(0.55, 'rgba(0, 0, 0, 0.22)');
	ambient.addColorStop(1, 'rgba(0, 0, 0, 0)');
	ctx.fillStyle = ambient;
	ctx.beginPath();
	ctx.ellipse(cx, bottomY + height * 0.018, bottleW * 0.95, height * 0.042, 0, 0, Math.PI * 2);
	ctx.fill();

	// Tight core occlusion shadow
	ctx.fillStyle = 'rgba(0, 0, 0, 0.45)';
	ctx.beginPath();
	ctx.ellipse(cx, bottomY + height * 0.008, bottleW * 0.48, height * 0.018, 0, 0, Math.PI * 2);
	ctx.fill();

	// Brushed metallic dropper collar
	const collarW = bottleW * 0.46;
	const collarH = bottleH * 0.14;
	const collarX = cx - collarW / 2;
	const collarY = by - collarH * 0.72;
	const collarGrad = ctx.createLinearGradient(collarX, collarY, collarX + collarW, collarY);
	collarGrad.addColorStop(0, '#1e2022');
	collarGrad.addColorStop(0.24, '#8d9296');
	collarGrad.addColorStop(0.45, '#e8ecf0');
	collarGrad.addColorStop(0.68, '#5f6468');
	collarGrad.addColorStop(1, '#1a1c1e');
	ctx.fillStyle = collarGrad;
	ctx.beginPath();
	ctx.roundRect(collarX, collarY, collarW, collarH, [6, 6, 3, 3]);
	ctx.fill();

	// Matte obsidian cap dome
	const capW = bottleW * 0.3;
	const capH = bottleH * 0.19;
	const capX = cx - capW / 2;
	const capY = collarY - capH + 4;
	const capGrad = ctx.createLinearGradient(capX, capY, capX + capW, capY);
	capGrad.addColorStop(0, '#141517');
	capGrad.addColorStop(0.32, '#3c3e42');
	capGrad.addColorStop(0.58, '#26282b');
	capGrad.addColorStop(1, '#0e0f10');
	ctx.fillStyle = capGrad;
	ctx.beginPath();
	ctx.roundRect(capX, capY, capW, capH, [capW * 0.42, capW * 0.42, 4, 4]);
	ctx.fill();

	// Bottle glass body with 3D cylindrical gradient
	const bodyGrad = ctx.createLinearGradient(bx, by, bx + bottleW, by);
	bodyGrad.addColorStop(0, 'rgba(182, 188, 190, 0.88)');
	bodyGrad.addColorStop(0.18, 'rgba(245, 246, 242, 0.96)');
	bodyGrad.addColorStop(0.42, 'rgba(222, 224, 218, 0.92)');
	bodyGrad.addColorStop(0.72, 'rgba(176, 180, 174, 0.90)');
	bodyGrad.addColorStop(0.92, 'rgba(218, 222, 214, 0.94)');
	bodyGrad.addColorStop(1, 'rgba(130, 134, 130, 0.9)');

	ctx.save();
	ctx.fillStyle = bodyGrad;
	ctx.beginPath();
	ctx.roundRect(bx, by, bottleW, bottleH, [bottleW * 0.24, bottleW * 0.24, bottleW * 0.08, bottleW * 0.08]);
	ctx.fill();

	// Vertical depth darkening along bottom glass base
	const baseGrad = ctx.createLinearGradient(cx, by, cx, bottomY);
	baseGrad.addColorStop(0, 'rgba(255,255,255,0.28)');
	baseGrad.addColorStop(0.15, 'rgba(255,255,255,0)');
	baseGrad.addColorStop(0.84, 'rgba(0,0,0,0)');
	baseGrad.addColorStop(1, 'rgba(20,22,20,0.34)');
	ctx.fillStyle = baseGrad;
	ctx.fill();

	// Soft left specular light rim
	const specLeft = ctx.createLinearGradient(bx + bottleW * 0.08, by, bx + bottleW * 0.22, by);
	specLeft.addColorStop(0, 'rgba(255,255,255,0)');
	specLeft.addColorStop(0.5, 'rgba(255,255,255,0.72)');
	specLeft.addColorStop(1, 'rgba(255,255,255,0)');
	ctx.fillStyle = specLeft;
	ctx.fillRect(bx + bottleW * 0.08, by + bottleH * 0.06, bottleW * 0.14, bottleH * 0.86);

	// Crisp right rim bounce
	const [ar, ag, ab] = parseHexRgb(accentColor);
	ctx.fillStyle = `rgba(${ar},${ag},${ab},0.42)`;
	ctx.fillRect(bx + bottleW * 0.9, by + bottleH * 0.12, bottleW * 0.05, bottleH * 0.74);

	// Matte cotton wrapped paper label
	const labelY = by + bottleH * 0.34;
	const labelH = bottleH * 0.44;
	const labelGrad = ctx.createLinearGradient(bx, labelY, bx + bottleW, labelY);
	labelGrad.addColorStop(0, '#dbd8d0');
	labelGrad.addColorStop(0.26, '#f8f6f1');
	labelGrad.addColorStop(0.75, '#f0ede6');
	labelGrad.addColorStop(1, '#c9c6be');
	ctx.fillStyle = labelGrad;
	ctx.fillRect(bx, labelY, bottleW, labelH);

	// Hairline accent rule on label
	ctx.fillStyle = accentColor;
	ctx.fillRect(bx + bottleW * 0.16, labelY + labelH * 0.16, bottleW * 0.68, 2);
	ctx.fillRect(bx + bottleW * 0.16, labelY + labelH * 0.84, bottleW * 0.68, 1);

	// Label typography
	ctx.fillStyle = '#181a17';
	const fontSize = Math.max(13, Math.round(bottleW * 0.115));
	ctx.font = `italic 600 ${fontSize}px "Playfair Display", Georgia, serif`;
	ctx.textAlign = 'center';
	ctx.textBaseline = 'middle';
	wrapText(ctx, productTitle.slice(0, 26), cx, labelY + labelH * 0.44, bottleW * 0.72, fontSize * 1.15, 2);

	ctx.fillStyle = '#5a5e56';
	ctx.font = `600 ${Math.max(8, Math.round(bottleW * 0.048))}px "Google Sans Flex", system-ui, sans-serif`;
	ctx.fillText('EDITION NO. 01', cx, labelY + labelH * 0.72);
	ctx.restore();
}

/**
 * Renders a studio product shot by running real pixel filtering inside Rust WASM
 * (apply_photoshoot_filter) over either the user's product photo, the template's
 * real studio scene photo, or a sculptural 3D-shaded bottle fallback.
 */
export async function renderPhotoshootCanvas(params: {
	productImageUrl: string;
	productTitle: string;
	templateId?: string;
	templateName: string;
	presetId: number;
	intensity: number;
	backdropColor: string;
	accentColor: string;
	lightingNote: string;
	width: number;
	height: number;
}): Promise<string> {
	const canvas = document.createElement('canvas');
	canvas.width = params.width;
	canvas.height = params.height;
	const ctx = canvas.getContext('2d');
	if (!ctx) return '';

	// Studio backdrop gradient
	const grad = ctx.createLinearGradient(0, 0, params.width, params.height);
	grad.addColorStop(0, params.backdropColor);
	grad.addColorStop(1, '#121314');
	ctx.fillStyle = grad;
	ctx.fillRect(0, 0, params.width, params.height);

	// Soft key light radial glow
	const glow = ctx.createRadialGradient(
		params.width * 0.5,
		params.height * 0.36,
		10,
		params.width * 0.5,
		params.height * 0.42,
		params.width * 0.68
	);
	const [ar, ag, ab] = parseHexRgb(params.accentColor);
	glow.addColorStop(0, `rgba(${ar},${ag},${ab},0.36)`);
	glow.addColorStop(1, 'rgba(0,0,0,0)');
	ctx.fillStyle = glow;
	ctx.fillRect(0, 0, params.width, params.height);

	const userImg = await loadImageSafe(params.productImageUrl);
	const tplVisual = getPhotoshootTemplateVisual(params.templateId ?? params.templateName);

	if (userImg) {
		// Subtle contact shadow plinth behind user product frame
		ctx.fillStyle = 'rgba(0,0,0,0.44)';
		ctx.beginPath();
		ctx.ellipse(
			params.width * 0.5,
			params.height * 0.74,
			params.width * 0.31,
			params.height * 0.036,
			0,
			0,
			Math.PI * 2
		);
		ctx.fill();

		try {
			const boxW = params.width * 0.68;
			const boxH = params.height * 0.54;
			const x = (params.width - boxW) / 2;
			const y = params.height * 0.19;
			ctx.save();
			ctx.shadowColor = 'rgba(0,0,0,0.45)';
			ctx.shadowBlur = 32;
			ctx.shadowOffsetY = 14;
			ctx.beginPath();
			ctx.roundRect(x, y, boxW, boxH, 24);
			ctx.fillStyle = '#18191a';
			ctx.fill();
			ctx.restore();

			ctx.save();
			ctx.beginPath();
			ctx.roundRect(x, y, boxW, boxH, 24);
			ctx.clip();
			drawCover(ctx, userImg, x, y, boxW, boxH);
			ctx.restore();

			ctx.strokeStyle = 'rgba(255,255,255,0.14)';
			ctx.lineWidth = 1.5;
			ctx.beginPath();
			ctx.roundRect(x, y, boxW, boxH, 24);
			ctx.stroke();
		} catch {
			drawSculpturalProduct(ctx, params.width, params.height, params.productTitle, params.accentColor);
		}
	} else {
		// No user product image: composite real template studio scene photo before WASM grading
		const sceneImg = await loadImageSafe(tplVisual.image);
		if (sceneImg) {
			try {
				drawCover(ctx, sceneImg, 0, 0, params.width, params.height);
				// Subtle editorial depth vignette so WASM grade & badge stay crisp
				const vig = ctx.createLinearGradient(0, params.height * 0.55, 0, params.height);
				vig.addColorStop(0, 'rgba(0,0,0,0)');
				vig.addColorStop(1, 'rgba(12,13,12,0.52)');
				ctx.fillStyle = vig;
				ctx.fillRect(0, 0, params.width, params.height);
			} catch {
				drawSculpturalProduct(ctx, params.width, params.height, params.productTitle, params.accentColor);
			}
		} else {
			drawSculpturalProduct(ctx, params.width, params.height, params.productTitle, params.accentColor);
		}
	}

	// Execute real pixel filter inside Rust WASM (only when canvas isn't CORS-tainted)
	try {
		const imgData = ctx.getImageData(0, 0, params.width, params.height);
		const filtered = await applyPhotoshootFilter(
			imgData.data,
			params.width,
			params.height,
			params.presetId,
			params.accentColor,
			params.intensity
		);
		ctx.putImageData(
			new ImageData(new Uint8ClampedArray(filtered), params.width, params.height),
			0,
			0
		);
	} catch {
		// Skip pixel readback if external image lacks CORS headers
	}

	// Subtle editorial corner badge with comfortable safe inset
	const badgeLabel = `${params.templateName} · WASM`;
	ctx.font = '600 12.5px "Google Sans Flex", system-ui, sans-serif';
	const textW = ctx.measureText(badgeLabel).width;
	const badgeX = 22;
	const badgeY = params.height - 54;
	const badgeH = 34;
	const pillW = Math.min(params.width - badgeX * 2, textW + 40);
	ctx.fillStyle = 'rgba(19, 19, 20, 0.72)';
	ctx.beginPath();
	ctx.roundRect(badgeX, badgeY, pillW, badgeH, 999);
	ctx.fill();

	// Accent dot
	ctx.fillStyle = params.accentColor;
	ctx.beginPath();
	ctx.arc(badgeX + 15, badgeY + badgeH / 2, 3.5, 0, Math.PI * 2);
	ctx.fill();

	ctx.fillStyle = '#f3f3ee';
	ctx.textAlign = 'left';
	ctx.textBaseline = 'middle';
	ctx.fillText(badgeLabel, badgeX + 26, badgeY + badgeH / 2);

	return canvas.toDataURL('image/png');
}

/**
 * Exports a campaign creative to crisp PNG using the Rust WASM layout solver!
 */
export async function exportCreativeToPng(
	creative: CampaignCreative,
	brandName: string
): Promise<string> {
	const spec = getAspectRatioSpec(creative.aspectRatio);
	const styleMap = {
		editorial_top: 0,
		split_bottom: 1,
		fullbleed_overlay: 2,
		card_frame: 3
	};
	const geom: LayoutGeometry = await computeLayoutGeometry({
		canvasW: spec.width,
		canvasH: spec.height,
		headlineLen: creative.headline.length,
		bodyLen: creative.subtext.length,
		hasCta: Boolean(creative.cta),
		styleId: styleMap[creative.layoutStyle] ?? 0
	});

	const canvas = document.createElement('canvas');
	canvas.width = spec.width;
	canvas.height = spec.height;
	const ctx = canvas.getContext('2d')!;
	ctx.fillStyle = creative.bgColor;
	ctx.fillRect(0, 0, spec.width, spec.height);

	const fallbackUrl = creative.imageUrl?.trim() || EDITORIAL_DEFAULTS[0];
	const img = (await loadImageSafe(fallbackUrl)) ?? (await loadImageSafe(EDITORIAL_DEFAULTS[0]));
	if (img) {
		ctx.save();
		if (creative.layoutStyle === 'card_frame') {
			ctx.beginPath();
			ctx.roundRect(geom.heroImage.x, geom.heroImage.y, geom.heroImage.w, geom.heroImage.h, 18);
			ctx.clip();
		} else if (creative.layoutStyle === 'editorial_top') {
			ctx.beginPath();
			ctx.roundRect(geom.heroImage.x, geom.heroImage.y, geom.heroImage.w, geom.heroImage.h, 24);
			ctx.clip();
		}
		drawCover(ctx, img, geom.heroImage.x, geom.heroImage.y, geom.heroImage.w, geom.heroImage.h);
		ctx.restore();
	} else {
		const g = ctx.createLinearGradient(
			geom.heroImage.x,
			geom.heroImage.y,
			geom.heroImage.x + geom.heroImage.w,
			geom.heroImage.y + geom.heroImage.h
		);
		g.addColorStop(0, creative.accentColor);
		g.addColorStop(1, '#181c04');
		ctx.fillStyle = g;
		ctx.beginPath();
		ctx.roundRect(geom.heroImage.x, geom.heroImage.y, geom.heroImage.w, geom.heroImage.h, 24);
		ctx.fill();
	}

	if (creative.layoutStyle === 'fullbleed_overlay') {
		const scrim = ctx.createLinearGradient(0, spec.height * 0.35, 0, spec.height);
		scrim.addColorStop(0, 'rgba(0,0,0,0)');
		scrim.addColorStop(1, 'rgba(13,14,12,0.88)');
		ctx.fillStyle = scrim;
		ctx.fillRect(0, 0, spec.width, spec.height);
	} else if (creative.layoutStyle === 'split_bottom') {
		ctx.fillStyle = creative.bgColor;
		ctx.beginPath();
		ctx.roundRect(
			Math.max(24, geom.headline.x - 28),
			Math.max(24, geom.headline.y - 28),
			Math.min(spec.width - 48, geom.headline.w + 56),
			spec.height - Math.max(24, geom.headline.y - 28) - 24,
			24
		);
		ctx.fill();
	} else if (creative.layoutStyle === 'card_frame') {
		ctx.strokeStyle = 'rgba(128,128,128,0.28)';
		ctx.lineWidth = 2;
		ctx.strokeRect(24, 24, spec.width - 48, spec.height - 48);
	}

	// Brand mark
	ctx.fillStyle = creative.textColor;
	ctx.font = `italic 600 ${Math.max(20, geom.logo.fontSize * 1.1)}px "${creative.fontHeading}", Georgia, serif`;
	ctx.textAlign = 'left';
	ctx.textBaseline = 'top';
	ctx.fillText(brandName, geom.logo.x, geom.logo.y);

	// Headline
	ctx.fillStyle = creative.textColor;
	ctx.font = `italic 600 ${geom.headline.fontSize}px "${creative.fontHeading}", Georgia, serif`;
	wrapText(
		ctx,
		creative.headline,
		geom.headline.x,
		geom.headline.y,
		geom.headline.w,
		geom.headline.fontSize * 1.12,
		3
	);

	// Subtext
	ctx.globalAlpha = 0.86;
	ctx.font = `400 ${geom.subtext.fontSize}px "${creative.fontBody}", system-ui, sans-serif`;
	wrapText(
		ctx,
		creative.subtext,
		geom.subtext.x,
		geom.subtext.y,
		geom.subtext.w,
		geom.subtext.fontSize * 1.38,
		4
	);
	ctx.globalAlpha = 1;

	// CTA Pill
	if (creative.cta) {
		ctx.fillStyle = creative.accentColor;
		ctx.beginPath();
		ctx.roundRect(geom.cta.x, geom.cta.y, geom.cta.w, geom.cta.h, 999);
		ctx.fill();
		ctx.fillStyle = pickInkOnBg(creative.accentColor);
		ctx.font = `600 ${geom.cta.fontSize}px "${creative.fontBody}", system-ui, sans-serif`;
		ctx.textAlign = 'center';
		ctx.textBaseline = 'middle';
		ctx.fillText(creative.cta, geom.cta.x + geom.cta.w / 2, geom.cta.y + geom.cta.h / 2);
	}

	return canvas.toDataURL('image/png');
}

/**
 * Renders a Promo Video storyboard to a real downloadable .webm Blob using
 * HTML5 Canvas + MediaRecorder + procedural WebAudio ambient pad!
 */
export async function recordStoryboardWebm(
	storyboard: VideoStoryboard,
	brandName: string,
	options: {
		musicEnabled: boolean;
		captionsEnabled: boolean;
		captionStyle?: CaptionStyleId;
		motionStyle?: MotionStyleId;
		onProgress?: (pct: number) => void;
	}
): Promise<Blob> {
	const capSpec =
		VIDEO_CAPTION_STYLES.find((c) => c.id === options.captionStyle) ?? VIDEO_CAPTION_STYLES[0];
	const motionSpec =
		VIDEO_MOTION_STYLES.find((m) => m.id === options.motionStyle) ?? VIDEO_MOTION_STYLES[0];
	const width = 540;
	const height = 960;
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	const ctx = canvas.getContext('2d')!;

	const images = await Promise.all(
		storyboard.scenes.map((s, idx) =>
			loadImageSafe(s.imageUrl?.trim() || EDITORIAL_DEFAULTS[idx % EDITORIAL_DEFAULTS.length])
		)
	);

	const stream = canvas.captureStream(30);
	let audioCtx: AudioContext | null = null;
	if (options.musicEnabled && typeof AudioContext !== 'undefined') {
		try {
			audioCtx = new AudioContext();
			const dest = audioCtx.createMediaStreamDestination();
			const gain = audioCtx.createGain();
			gain.gain.value = 0.08;
			const osc1 = audioCtx.createOscillator();
			const osc2 = audioCtx.createOscillator();
			osc1.type = 'sine';
			osc2.type = 'triangle';
			osc1.frequency.value = 220;
			osc2.frequency.value = 329.63;
			osc1.connect(gain);
			osc2.connect(gain);
			gain.connect(dest);
			osc1.start();
			osc2.start();
			for (const t of dest.stream.getAudioTracks()) stream.addTrack(t);
		} catch {
			// continue silent
		}
	}

	const mimeType = MediaRecorder.isTypeSupported('video/webm;codecs=vp9')
		? 'video/webm;codecs=vp9'
		: 'video/webm';
	const recorder = new MediaRecorder(stream, { mimeType });
	const chunks: BlobPart[] = [];
	recorder.ondataavailable = (e) => {
		if (e.data.size > 0) chunks.push(e.data);
	};

	const totalMs = Math.max(3000, storyboard.totalDurationSec * 1000);
	const start = performance.now();

	const drawFrame = (elapsedMs: number) => {
		let acc = 0;
		let sceneIdx = 0;
		let localT = 0;
		for (let i = 0; i < storyboard.scenes.length; i++) {
			const dur = storyboard.scenes[i].durationSec * 1000;
			if (elapsedMs < acc + dur || i === storyboard.scenes.length - 1) {
				sceneIdx = i;
				localT = Math.min(1, Math.max(0, (elapsedMs - acc) / Math.max(1, dur)));
				break;
			}
			acc += dur;
		}
		const scene = storyboard.scenes[sceneIdx];
		ctx.fillStyle = scene.bgColor || '#181c04';
		ctx.fillRect(0, 0, width, height);

		const img = images[sceneIdx];
		const baseZoom = motionSpec.zoomStart + localT * (motionSpec.zoomEnd - motionSpec.zoomStart);
		const scale =
			scene.cameraMotion === 'zoom_out'
				? motionSpec.zoomEnd - localT * 0.08
				: baseZoom;
		const panX =
			scene.cameraMotion === 'pan_left'
				? (0.5 - localT) * 28
				: scene.cameraMotion === 'pan_right'
					? (localT - 0.5) * 28
					: 0;

		if (img) {
			ctx.save();
			ctx.translate(width / 2 + panX, height / 2);
			ctx.scale(scale, scale);
			drawCover(ctx, img, -width / 2, -height / 2, width, height);
			ctx.restore();
		} else {
			const g = ctx.createRadialGradient(
				width * (0.3 + localT * 0.4),
				height * 0.35,
				20,
				width / 2,
				height / 2,
				height * 0.6
			);
			g.addColorStop(0, scene.accentColor || '#c5d18c');
			g.addColorStop(1, scene.bgColor || '#131314');
			ctx.fillStyle = g;
			ctx.fillRect(0, 0, width, height);
		}

		// Gradient scrim
		const scrim = ctx.createLinearGradient(0, height * 0.4, 0, height);
		scrim.addColorStop(0, 'rgba(0,0,0,0)');
		scrim.addColorStop(1, 'rgba(13,14,12,0.88)');
		ctx.fillStyle = scrim;
		ctx.fillRect(0, 0, width, height);

		// Top brand pill
		ctx.fillStyle = 'rgba(19,19,20,0.6)';
		ctx.beginPath();
		ctx.roundRect(28, 32, 220, 38, 999);
		ctx.fill();
		ctx.fillStyle = scene.accentColor || '#c5d18c';
		ctx.font = 'italic 600 17px "Playfair Display", Georgia, serif';
		ctx.textAlign = 'left';
		ctx.textBaseline = 'middle';
		ctx.fillText(brandName.slice(0, 20), 46, 51);

		// Scene headline
		ctx.fillStyle = '#f5f5f0';
		ctx.font = 'italic 600 42px "Playfair Display", Georgia, serif';
		wrapText(ctx, scene.headline, 32, height * 0.66, width - 64, 48, 3);

		// Captions (WCAG-safe style preset from vargHQ/caption-styles)
		if (options.captionsEnabled && scene.caption) {
			const capText = capSpec.uppercase ? scene.caption.toUpperCase() : scene.caption;
			const capX = 28;
			const capY = height * 0.78;
			const capW = width - 56;
			ctx.fillStyle = capSpec.bg;
			ctx.strokeStyle = capSpec.border;
			ctx.lineWidth = 1.5;
			ctx.beginPath();
			ctx.roundRect(capX, capY, capW, 112, 16);
			ctx.fill();
			ctx.stroke();
			ctx.fillStyle = capSpec.fg;
			ctx.font = `${capSpec.fontWeight} 19px "Google Sans Flex", system-ui, sans-serif`;
			ctx.textAlign = 'left';
			ctx.textBaseline = 'top';
			wrapText(ctx, capText, capX + 18, capY + 18, capW - 36, 26, 3);
		}

		if (motionSpec.letterbox) {
			ctx.fillStyle = '#09090a';
			ctx.fillRect(0, 0, width, 54);
			ctx.fillRect(0, height - 54, width, 54);
		}

		// Progress bar
		ctx.fillStyle = 'rgba(255,255,255,0.22)';
		ctx.fillRect(28, height - 24, width - 56, 4);
		ctx.fillStyle = scene.accentColor || '#c5d18c';
		ctx.fillRect(28, height - 24, (width - 56) * Math.min(1, elapsedMs / totalMs), 4);
	};

	return new Promise<Blob>((resolve) => {
		recorder.onstop = () => {
			audioCtx?.close().catch(() => {});
			resolve(new Blob(chunks, { type: mimeType }));
		};
		recorder.start();

		const tick = () => {
			const elapsed = performance.now() - start;
			drawFrame(elapsed);
			options.onProgress?.(Math.min(100, Math.round((elapsed / totalMs) * 100)));
			if (elapsed < totalMs) {
				requestAnimationFrame(tick);
			} else {
				recorder.stop();
			}
		};
		requestAnimationFrame(tick);
	});
}
