export interface WasmExports extends WebAssembly.Exports {
	memory: WebAssembly.Memory;
	alloc: (len: number) => number;
	dealloc: (ptr: number, len: number) => void;
	wcag_contrast_ratio: (
		r1: number,
		g1: number,
		b1: number,
		r2: number,
		g2: number,
		b2: number
	) => number;
	pick_accessible_text_color: (bgR: number, bgG: number, bgB: number) => number;
	rgb_to_hsl_cmyk: (r: number, g: number, b: number, outPtr: number) => void;
	extract_brand_palette: (rgbaPtr: number, byteLen: number, k: number, outRgbPtr: number) => number;
	apply_photoshoot_filter: (
		rgbaPtr: number,
		width: number,
		height: number,
		presetId: number,
		accentR: number,
		accentG: number,
		accentB: number,
		intensity: number
	) => void;
	compute_layout_geometry: (
		canvasW: number,
		canvasH: number,
		headlineLen: number,
		bodyLen: number,
		hasCta: number,
		styleId: number,
		outRectsPtr: number
	) => number;
}

export interface LayoutBox {
	x: number;
	y: number;
	w: number;
	h: number;
	fontSize: number;
}

export interface LayoutGeometry {
	logo: LayoutBox;
	heroImage: LayoutBox;
	headline: LayoutBox;
	subtext: LayoutBox;
	cta: LayoutBox;
}

export interface ColorSpaceInfo {
	hex: string;
	rgb: { r: number; g: number; b: number; label: string };
	hsl: { h: number; s: number; l: number; label: string };
	cmyk: { c: number; m: number; y: number; k: number; label: string };
}

let cachedExports: WasmExports | null = null;
let loadingPromise: Promise<WasmExports> | null = null;

export function parseHexRgb(hex: string): [number, number, number] {
	const cleaned = hex.trim().replace(/^#/, '');
	const normalized =
		cleaned.length === 3
			? cleaned
					.split('')
					.map((ch) => ch + ch)
					.join('')
			: cleaned.padEnd(6, '0').slice(0, 6);
	const r = Number.parseInt(normalized.slice(0, 2), 16);
	const g = Number.parseInt(normalized.slice(2, 4), 16);
	const b = Number.parseInt(normalized.slice(4, 6), 16);
	return [Number.isFinite(r) ? r : 19, Number.isFinite(g) ? g : 19, Number.isFinite(b) ? b : 20];
}

export function rgbToHex(r: number, g: number, b: number): string {
	const clamp = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
	return (
		'#' +
		[clamp(r), clamp(g), clamp(b)]
			.map((v) => v.toString(16).padStart(2, '0'))
			.join('')
			.toLowerCase()
	);
}

export async function loadPomelliWasm(): Promise<WasmExports> {
	if (cachedExports) return cachedExports;
	if (loadingPromise) return loadingPromise;

	loadingPromise = (async () => {
		let bytes: ArrayBuffer;
		if (typeof window !== 'undefined' && typeof fetch === 'function') {
			const res = await fetch('/wasm/pomelli_wasm.wasm');
			if (!res.ok) {
				throw new Error(`Failed to fetch WASM binary: ${res.status} ${res.statusText}`);
			}
			bytes = await res.arrayBuffer();
		} else {
			const fs = await import('node:fs/promises');
			const path = await import('node:path');
			const candidates = [
				path.resolve(process.cwd(), 'static/wasm/pomelli_wasm.wasm'),
				path.resolve(process.cwd(), 'build/client/wasm/pomelli_wasm.wasm'),
				path.resolve(process.cwd(), 'rust-wasm/target/wasm32-unknown-unknown/release/pomelli_wasm.wasm')
			];
			let found: Buffer | null = null;
			for (const p of candidates) {
				try {
					found = await fs.readFile(p);
					break;
				} catch {
					// try next
				}
			}
			if (!found) {
				throw new Error(`Could not locate pomelli_wasm.wasm in: ${candidates.join(', ')}`);
			}
			bytes = found.buffer.slice(found.byteOffset, found.byteOffset + found.byteLength) as ArrayBuffer;
		}
		const { instance } = await WebAssembly.instantiate(bytes, {});
		cachedExports = instance.exports as WasmExports;
		return cachedExports;
	})();

	try {
		return await loadingPromise;
	} catch (err) {
		loadingPromise = null;
		throw err;
	}
}

export async function wcagContrastRatio(hexA: string, hexB: string): Promise<number> {
	const wasm = await loadPomelliWasm();
	const [r1, g1, b1] = parseHexRgb(hexA);
	const [r2, g2, b2] = parseHexRgb(hexB);
	return wasm.wcag_contrast_ratio(r1, g1, b1, r2, g2, b2);
}

export async function pickAccessibleTextColor(bgHex: string): Promise<string> {
	const wasm = await loadPomelliWasm();
	const [r, g, b] = parseHexRgb(bgHex);
	const packed = wasm.pick_accessible_text_color(r, g, b) >>> 0;
	return '#' + packed.toString(16).padStart(6, '0').toLowerCase();
}

export async function rgbToHslCmyk(hex: string): Promise<ColorSpaceInfo> {
	const wasm = await loadPomelliWasm();
	const [r, g, b] = parseHexRgb(hex);
	const outPtr = wasm.alloc(7 * 4);
	try {
		wasm.rgb_to_hsl_cmyk(r, g, b, outPtr);
		// Re-read memory.buffer after WASM call in case memory grew
		const view = new Float32Array(wasm.memory.buffer, outPtr, 7);
		const [h, s, l, c, m, y, k] = Array.from(view);
		return {
			hex: rgbToHex(r, g, b).toUpperCase(),
			rgb: { r, g, b, label: `${r}, ${g}, ${b}` },
			hsl: { h, s, l, label: `${Math.round(h)}° ${Math.round(s)}% ${Math.round(l)}%` },
			cmyk: { c, m, y, k, label: `${Math.round(c)}% ${Math.round(m)}% ${Math.round(y)}% ${Math.round(k)}%` }
		};
	} finally {
		wasm.dealloc(outPtr, 7 * 4);
	}
}

export async function extractBrandPalette(
	rgba: Uint8Array | Uint8ClampedArray,
	k = 4
): Promise<string[]> {
	const wasm = await loadPomelliWasm();
	const safeK = Math.max(1, Math.min(12, Math.floor(k)));
	const inLen = rgba.byteLength;
	const outLen = safeK * 3;
	const inPtr = wasm.alloc(inLen);
	const outPtr = wasm.alloc(outLen);
	try {
		new Uint8Array(wasm.memory.buffer, inPtr, inLen).set(
			new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.byteLength)
		);
		const written = wasm.extract_brand_palette(inPtr, inLen, safeK, outPtr);
		const out = new Uint8Array(wasm.memory.buffer, outPtr, written * 3);
		const colors: string[] = [];
		for (let i = 0; i < written; i++) {
			colors.push(rgbToHex(out[i * 3], out[i * 3 + 1], out[i * 3 + 2]));
		}
		return colors;
	} finally {
		wasm.dealloc(inPtr, inLen);
		wasm.dealloc(outPtr, outLen);
	}
}

export async function applyPhotoshootFilter(
	rgba: Uint8ClampedArray,
	width: number,
	height: number,
	presetId: number,
	accentHex: string,
	intensity = 0.85
): Promise<Uint8ClampedArray> {
	const wasm = await loadPomelliWasm();
	const [ar, ag, ab] = parseHexRgb(accentHex);
	const len = rgba.byteLength;
	const ptr = wasm.alloc(len);
	try {
		new Uint8Array(wasm.memory.buffer, ptr, len).set(
			new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.byteLength)
		);
		wasm.apply_photoshoot_filter(ptr, width, height, presetId, ar, ag, ab, intensity);
		return new Uint8ClampedArray(new Uint8Array(wasm.memory.buffer, ptr, len).slice());
	} finally {
		wasm.dealloc(ptr, len);
	}
}

export async function computeLayoutGeometry(params: {
	canvasW: number;
	canvasH: number;
	headlineLen: number;
	bodyLen: number;
	hasCta: boolean;
	styleId: number;
}): Promise<LayoutGeometry> {
	const wasm = await loadPomelliWasm();
	const byteLen = 25 * 4;
	const outPtr = wasm.alloc(byteLen);
	try {
		wasm.compute_layout_geometry(
			params.canvasW,
			params.canvasH,
			params.headlineLen,
			params.bodyLen,
			params.hasCta ? 1 : 0,
			params.styleId,
			outPtr
		);
		const vals = Array.from(new Float32Array(wasm.memory.buffer, outPtr, 25));
		const box = (slot: number): LayoutBox => ({
			x: vals[slot * 5],
			y: vals[slot * 5 + 1],
			w: vals[slot * 5 + 2],
			h: vals[slot * 5 + 3],
			fontSize: vals[slot * 5 + 4]
		});
		return {
			logo: box(0),
			heroImage: box(1),
			headline: box(2),
			subtext: box(3),
			cta: box(4)
		};
	} finally {
		wasm.dealloc(outPtr, byteLen);
	}
}
