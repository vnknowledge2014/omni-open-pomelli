import { PHOTOSHOOT_TEMPLATES } from './photoshoot-templates';

export const EDITORIAL_DEFAULTS = [
	'/images/editorial/matcha-pour.png',
	'/images/editorial/matcha-tin.png',
	'/images/editorial/cafe-stillness.png',
	'/images/editorial/brand-gift-set.png'
] as const;

export const MODEL_PREF_FAN_IMAGE = '/images/editorial/model-portraits.png';

export const LANDING_COLLAGE_IMAGES = {
	skincare: '/images/editorial/skincare-bottle.png',
	crafted: '/images/editorial/matcha-pour.png',
	studio: '/images/editorial/matcha-tin.png',
	clover: '/images/editorial/cafe-stillness.png'
} as const;

export const VIDEO_MODE_POSTERS = {
	animation: '/images/video/mode-animation.png',
	narrative: '/images/video/mode-narrative.png',
	demo: '/images/video/mode-demo.png',
	supercut: '/images/video/mode-supercut.png'
} as const;

export const PHOTOSHOOT_LANDING_QUAD = [
	{ label: 'Studio', image: '/images/photoshoot/studio-clean.png' },
	{ label: 'Fruit Burst', image: '/images/photoshoot/fruit-burst.png' },
	{ label: 'Floating', image: '/images/photoshoot/floating.png' },
	{ label: 'In Use', image: '/images/photoshoot/in-use.png' }
] as const;

export interface PhotoshootVisualSpec {
	image: string;
	filter: string;
}

const PHOTOSHOOT_VISUAL_MAP: Record<string, PhotoshootVisualSpec> = {
	// Style Inspirations (10)
	'style-cozy-winter': {
		image: '/images/photoshoot/cozy-winter.png',
		filter: 'none'
	},
	'style-on-ice': {
		image: '/images/photoshoot/on-ice.png',
		filter: 'none'
	},
	'style-fruit-burst': {
		image: '/images/photoshoot/fruit-burst.png',
		filter: 'none'
	},
	'style-plastique-pop': {
		image: '/images/photoshoot/plastique-pop.png',
		filter: 'none'
	},
	'style-watercolor': {
		image: '/images/editorial/skincare-bottle.png',
		filter: 'saturate(0.72) contrast(0.92) brightness(1.06) sepia(0.08)'
	},
	'style-in-my-bag': {
		image: '/images/photoshoot/flatlay.png',
		filter: 'contrast(1.04) saturate(0.96) sepia(0.05)'
	},
	'style-mangacore': {
		image: '/images/photoshoot/plastique-pop.png',
		filter: 'contrast(1.22) saturate(1.28) hue-rotate(-14deg)'
	},
	'style-liquid-metal': {
		image: '/images/photoshoot/liquid-metal.png',
		filter: 'none'
	},
	'style-amber-hour': {
		image: '/images/photoshoot/amber-hour.png',
		filter: 'none'
	},
	'style-vintage-tea': {
		image: '/images/editorial/matcha-pour.png',
		filter: 'sepia(0.24) contrast(0.95) brightness(0.94) saturate(0.86)'
	},

	// Product shots: Consumables (6)
	'cons-studio': {
		image: '/images/photoshoot/studio-clean.png',
		filter: 'none'
	},
	'cons-floating': {
		image: '/images/photoshoot/floating.png',
		filter: 'none'
	},
	'cons-ingredient': {
		image: '/images/photoshoot/ingredient.png',
		filter: 'none'
	},
	'cons-in-use': {
		image: '/images/photoshoot/in-use.png',
		filter: 'none'
	},
	'cons-contextual': {
		image: '/images/photoshoot/contextual.png',
		filter: 'none'
	},
	'cons-christmas': {
		image: '/images/editorial/brand-gift-set.png',
		filter: 'contrast(1.08) saturate(1.12) brightness(0.92) hue-rotate(-10deg)'
	},

	// Product shots: Beauty (7)
	'beauty-studio': {
		image: '/images/editorial/skincare-bottle.png',
		filter: 'contrast(1.03) brightness(1.02) saturate(0.92)'
	},
	'beauty-floating': {
		image: '/images/photoshoot/on-ice.png',
		filter: 'brightness(1.06) contrast(1.05) hue-rotate(8deg) saturate(0.88)'
	},
	'beauty-ingredient': {
		image: '/images/photoshoot/ingredient.png',
		filter: 'saturate(0.76) brightness(1.04) contrast(0.96) hue-rotate(16deg)'
	},
	'beauty-in-use': {
		image: '/images/editorial/model-portraits.png',
		filter: 'brightness(1.03) saturate(0.95) sepia(0.08)'
	},
	'beauty-contextual': {
		image: '/images/photoshoot/amber-hour.png',
		filter: 'brightness(1.04) saturate(0.84) contrast(0.97)'
	},
	'beauty-flatlay': {
		image: '/images/photoshoot/flatlay.png',
		filter: 'brightness(1.05) saturate(0.86) sepia(0.06)'
	},
	'beauty-christmas': {
		image: '/images/editorial/brand-gift-set.png',
		filter: 'contrast(1.1) brightness(0.88) sepia(0.2) saturate(1.15)'
	},

	// Product shots: General (7)
	'gen-studio': {
		image: '/images/photoshoot/studio-clean.png',
		filter: 'saturate(0.65) contrast(1.05) brightness(0.98)'
	},
	'gen-floating': {
		image: '/images/photoshoot/floating.png',
		filter: 'saturate(0.55) contrast(1.08) brightness(0.96)'
	},
	'gen-in-use': {
		image: '/images/photoshoot/in-use.png',
		filter: 'saturate(0.84) contrast(1.04) brightness(0.97)'
	},
	'gen-contextual': {
		image: '/images/editorial/cafe-stillness.png',
		filter: 'contrast(1.04) brightness(0.98) saturate(0.9)'
	},
	'gen-ingredient': {
		image: '/images/editorial/matcha-tin.png',
		filter: 'sepia(0.14) contrast(1.06) brightness(0.94)'
	},
	'gen-flatlay': {
		image: '/images/photoshoot/flatlay.png',
		filter: 'saturate(0.72) contrast(1.08) brightness(0.99)'
	},
	'gen-christmas': {
		image: '/images/editorial/brand-gift-set.png',
		filter: 'contrast(1.06) brightness(0.96) saturate(1.02)'
	},

	// Product shots: Fashion (4)
	'fash-model-try-on': {
		image: '/images/editorial/model-portraits.png',
		filter: 'contrast(1.04) saturate(0.92)'
	},
	'fash-in-use': {
		image: '/images/photoshoot/in-use.png',
		filter: 'sepia(0.14) contrast(1.06) saturate(1.06)'
	},
	'fash-flatlay': {
		image: '/images/photoshoot/flatlay.png',
		filter: 'sepia(0.12) contrast(1.03) brightness(0.95) saturate(0.8)'
	},
	'fash-christmas': {
		image: '/images/photoshoot/cozy-winter.png',
		filter: 'contrast(1.1) brightness(0.88) sepia(0.16) saturate(0.95)'
	},

	// Product shots: Amazon Product Images (4)
	'amz-product-image': {
		image: '/images/photoshoot/studio-clean.png',
		filter: 'brightness(1.14) contrast(1.06) saturate(0.88)'
	},
	'amz-flatlay': {
		image: '/images/photoshoot/flatlay.png',
		filter: 'brightness(1.1) contrast(1.08) saturate(0.82)'
	},
	'amz-in-use': {
		image: '/images/photoshoot/contextual.png',
		filter: 'brightness(1.06) contrast(1.04) saturate(0.96)'
	},
	'amz-contextual': {
		image: '/images/editorial/cafe-stillness.png',
		filter: 'brightness(1.07) contrast(1.02) saturate(0.94)'
	},

	// Product shots: Home (5)
	'home-studio': {
		image: '/images/editorial/matcha-tin.png',
		filter: 'brightness(1.04) saturate(0.82) contrast(0.98)'
	},
	'home-flatlay': {
		image: '/images/photoshoot/flatlay.png',
		filter: 'sepia(0.16) contrast(0.98) brightness(0.97) saturate(0.9)'
	},
	'home-in-use': {
		image: '/images/editorial/matcha-pour.png',
		filter: 'brightness(1.02) saturate(0.96) contrast(1.02)'
	},
	'home-contextual': {
		image: '/images/editorial/cafe-stillness.png',
		filter: 'none'
	},
	'home-christmas': {
		image: '/images/photoshoot/amber-hour.png',
		filter: 'contrast(1.09) brightness(0.9) sepia(0.18) saturate(1.1)'
	}
};

const FALLBACK_IMAGES = [
	'/images/photoshoot/studio-clean.png',
	'/images/editorial/matcha-pour.png',
	'/images/editorial/matcha-tin.png',
	'/images/editorial/cafe-stillness.png',
	'/images/photoshoot/amber-hour.png',
	'/images/photoshoot/flatlay.png'
];

export function getPhotoshootTemplateVisual(templateId: string): PhotoshootVisualSpec {
	const direct = PHOTOSHOOT_VISUAL_MAP[templateId];
	if (direct) return direct;

	const idx = PHOTOSHOOT_TEMPLATES.findIndex((t) => t.id === templateId);
	const safeIdx = idx >= 0 ? idx : Math.abs(hashId(templateId));
	return {
		image: FALLBACK_IMAGES[safeIdx % FALLBACK_IMAGES.length],
		filter: 'none'
	};
}

function hashId(value: string): number {
	let hash = 0;
	for (let i = 0; i < value.length; i++) {
		hash = (hash * 31 + value.charCodeAt(i)) | 0;
	}
	return hash;
}
