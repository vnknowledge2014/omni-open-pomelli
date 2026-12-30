export interface PhotoshootTemplate {
	id: string;
	name: string;
	category:
		| 'Style Inspirations'
		| 'Product shots: Consumables'
		| 'Product shots: Beauty'
		| 'Product shots: General'
		| 'Product shots: Fashion'
		| 'Product shots: Amazon Product Images'
		| 'Product shots: Home';
	presetId: number;
	intensity: number;
	swatchBg: string;
	swatchAccent: string;
	mood: string;
	promptHint: string;
}

export const PHOTOSHOOT_CATEGORIES: PhotoshootTemplate['category'][] = [
	'Style Inspirations',
	'Product shots: Consumables',
	'Product shots: Beauty',
	'Product shots: General',
	'Product shots: Fashion',
	'Product shots: Amazon Product Images',
	'Product shots: Home'
];

/**
 * Exact 43 curated templates observed on Google Labs Pomelli (/u/0/pomelli/photoshoot)
 * grouped across all 7 categories, mapped to Rust WASM pixel-filter preset IDs (0..10).
 */
export const PHOTOSHOOT_TEMPLATES: PhotoshootTemplate[] = [
	// Style Inspirations (10)
	{ id: 'style-cozy-winter', name: 'Cozy Winter', category: 'Style Inspirations', presetId: 1, intensity: 0.92, swatchBg: '#3d4c5b', swatchAccent: '#e8dfd1', mood: 'warm snow knitwear', promptHint: 'Soft winter sunlight, knitted wool texture, frost-kissed window light, cozy editorial mood' },
	{ id: 'style-on-ice', name: 'On Ice', category: 'Style Inspirations', presetId: 2, intensity: 0.95, swatchBg: '#9ab9c9', swatchAccent: '#dff5ff', mood: 'crisp glacial water', promptHint: 'Crystal ice cubes, condensation droplets, cool specular reflections, high-contrast studio shot' },
	{ id: 'style-fruit-burst', name: 'Fruit Burst', category: 'Style Inspirations', presetId: 3, intensity: 0.9, swatchBg: '#c9a216', swatchAccent: '#f9e253', mood: 'vibrant citrus fresh', promptHint: 'Sliced citrus fruits, sunlit tabletop, energetic saturated color palette, crisp shadow play' },
	{ id: 'style-plastique-pop', name: 'Plastique Pop', category: 'Style Inspirations', presetId: 4, intensity: 0.88, swatchBg: '#8e8f96', swatchAccent: '#d9ecff', mood: 'glossy editorial pop', promptHint: 'Translucent vinyl bag, clean pop-art studio backdrop, glossy acrylic specular highlights' },
	{ id: 'style-watercolor', name: 'Watercolor', category: 'Style Inspirations', presetId: 5, intensity: 0.92, swatchBg: '#a69d94', swatchAccent: '#f0e7db', mood: 'soft painterly pastel', promptHint: 'Soft washed cotton paper backdrop, muted pastel hues, gentle diffused overhead light' },
	{ id: 'style-in-my-bag', name: 'In My Bag', category: 'Style Inspirations', presetId: 10, intensity: 0.72, swatchBg: '#5a5047', swatchAccent: '#c5d18c', mood: 'everyday flatlay carry', promptHint: 'Curated lifestyle tote bag flatlay with everyday essentials on warm stone surface' },
	{ id: 'style-mangacore', name: 'Mangacore', category: 'Style Inspirations', presetId: 9, intensity: 0.85, swatchBg: '#27232c', swatchAccent: '#ff6b9d', mood: 'bold graphic anime', promptHint: 'High-contrast graphic poster framing, halftone shadow accents, bold pop framing' },
	{ id: 'style-liquid-metal', name: 'Liquid Metal', category: 'Style Inspirations', presetId: 8, intensity: 0.94, swatchBg: '#2b3038', swatchAccent: '#cfd8e3', mood: 'chrome metallic futuristic', promptHint: 'Molten chrome pedestal, crisp silver rim lighting, futuristic luxury studio' },
	{ id: 'style-amber-hour', name: 'Amber Hour', category: 'Style Inspirations', presetId: 6, intensity: 0.92, swatchBg: '#6d3e1e', swatchAccent: '#f6b36b', mood: 'golden hour warm', promptHint: 'Low golden-hour sun shafts, warm terracotta shadows, organic wood grain surface' },
	{ id: 'style-vintage-tea', name: 'Vintage Tea', category: 'Style Inspirations', presetId: 7, intensity: 0.9, swatchBg: '#4c3e32', swatchAccent: '#d4bfa4', mood: 'nostalgic analog film', promptHint: 'Warm analog film grain, linen cloth, aged ceramic props, quiet editorial stillness' },

	// Product shots: Consumables (6)
	{ id: 'cons-studio', name: 'Studio', category: 'Product shots: Consumables', presetId: 0, intensity: 0.9, swatchBg: '#2e3033', swatchAccent: '#e3e3e3', mood: 'clean softbox commercial', promptHint: 'Minimal seamless studio backdrop, diffused softbox lighting, crisp grounded contact shadow' },
	{ id: 'cons-floating', name: 'Floating', category: 'Product shots: Consumables', presetId: 2, intensity: 0.7, swatchBg: '#2a4147', swatchAccent: '#90c2cf', mood: 'dynamic zero-gravity', promptHint: 'Mid-air dynamic tilt, suspended droplets or leaves, dramatic directional rim light' },
	{ id: 'cons-ingredient', name: 'Ingredient', category: 'Product shots: Consumables', presetId: 3, intensity: 0.82, swatchBg: '#6c8d1f', swatchAccent: '#d6ee72', mood: 'botanical raw ingredients', promptHint: 'Surrounded by fresh raw hero ingredients, vibrant top-down daylight, crisp organic textures' },
	{ id: 'cons-in-use', name: 'In Use', category: 'Product shots: Consumables', presetId: 6, intensity: 0.65, swatchBg: '#465e6d', swatchAccent: '#f4c79a', mood: 'authentic human lifestyle', promptHint: 'Real-world moment being enjoyed in natural daylight, shallow depth of field, warm skin tones' },
	{ id: 'cons-contextual', name: 'Contextual', category: 'Product shots: Consumables', presetId: 10, intensity: 0.75, swatchBg: '#626c57', swatchAccent: '#d2dfb0', mood: 'pouring table scene', promptHint: 'Served on ceramic tray beside glassware, linen napkin, gentle morning shadows' },
	{ id: 'cons-christmas', name: 'Christmas', category: 'Product shots: Consumables', presetId: 1, intensity: 0.75, swatchBg: '#4a1d1f', swatchAccent: '#e8d7b2', mood: 'festive evergreen warm', promptHint: 'Pine sprigs, warm candle bokeh, deep crimson and brass holiday accents' },

	// Product shots: Beauty (7)
	{ id: 'beauty-studio', name: 'Studio', category: 'Product shots: Beauty', presetId: 0, intensity: 0.88, swatchBg: '#37353b', swatchAccent: '#f3eef7', mood: 'clean clinical vanity', promptHint: 'Matte stone plinth, whisper-soft specular highlights, ultra-clean beauty studio' },
	{ id: 'beauty-floating', name: 'Floating', category: 'Product shots: Beauty', presetId: 4, intensity: 0.75, swatchBg: '#333b49', swatchAccent: '#cde2ff', mood: 'weightless serum droplet', promptHint: 'Suspended bottle with translucent splash arc, glossy high-key reflection' },
	{ id: 'beauty-ingredient', name: 'Ingredient', category: 'Product shots: Beauty', presetId: 5, intensity: 0.72, swatchBg: '#4f5d4b', swatchAccent: '#dbe8cf', mood: 'botanical apothecary', promptHint: 'Dewy botanical leaves, glass pipette texture, natural apothecary composition' },
	{ id: 'beauty-in-use', name: 'In Use', category: 'Product shots: Beauty', presetId: 6, intensity: 0.62, swatchBg: '#6b4d44', swatchAccent: '#f4d6c8', mood: 'radiant skincare ritual', promptHint: 'Warm morning bathroom mirror glow, soft tactile application, serene mood' },
	{ id: 'beauty-contextual', name: 'Contextual', category: 'Product shots: Beauty', presetId: 10, intensity: 0.74, swatchBg: '#575049', swatchAccent: '#e7dcd0', mood: 'travertine shelf', promptHint: 'Travertine stone ledge, dappled palm leaf shadows, minimal spa ambiance' },
	{ id: 'beauty-flatlay', name: 'Flatlay', category: 'Product shots: Beauty', presetId: 5, intensity: 0.68, swatchBg: '#6c6260', swatchAccent: '#f2e8e4', mood: 'overhead curated routine', promptHint: 'Overhead 90-degree flatlay with cream swatches and silk ribbon accents' },
	{ id: 'beauty-christmas', name: 'Christmas', category: 'Product shots: Beauty', presetId: 6, intensity: 0.8, swatchBg: '#4a1c22', swatchAccent: '#f0cf88', mood: 'velvet holiday gift', promptHint: 'Burgundy velvet ribbon, brushed gold shimmer, cozy festive vanity glow' },

	// Product shots: General (7)
	{ id: 'gen-studio', name: 'Studio', category: 'Product shots: General', presetId: 0, intensity: 0.9, swatchBg: '#27292c', swatchAccent: '#d9dde2', mood: 'balanced cyclorama', promptHint: 'Neutral architectural cyclorama sweep, balanced three-point key and rim light' },
	{ id: 'gen-floating', name: 'Floating', category: 'Product shots: General', presetId: 8, intensity: 0.75, swatchBg: '#2d343d', swatchAccent: '#c4d2e0', mood: 'elevated hero levitation', promptHint: 'Zero-gravity elevation over subtle gradient horizon, crisp shadow drop' },
	{ id: 'gen-in-use', name: 'In Use', category: 'Product shots: General', presetId: 10, intensity: 0.65, swatchBg: '#464a42', swatchAccent: '#ced6b6', mood: 'hands-on lifestyle', promptHint: 'Hands interacting naturally with product in bright contemporary workspace' },
	{ id: 'gen-contextual', name: 'Contextual', category: 'Product shots: General', presetId: 6, intensity: 0.68, swatchBg: '#4c463d', swatchAccent: '#dfc9ae', mood: 'architectural table', promptHint: 'Warm oak and brushed concrete interior, natural window side-lighting' },
	{ id: 'gen-ingredient', name: 'Ingredient', category: 'Product shots: General', presetId: 7, intensity: 0.78, swatchBg: '#3e3932', swatchAccent: '#c9b79f', mood: 'craft materials study', promptHint: 'Deconstructed raw materials arranged neatly alongside finished hero object' },
	{ id: 'gen-flatlay', name: 'Flatlay', category: 'Product shots: General', presetId: 5, intensity: 0.7, swatchBg: '#50524e', swatchAccent: '#e4e6df', mood: 'overhead geometric grid', promptHint: 'Geometric knolling overhead layout on matte architectural paper' },
	{ id: 'gen-christmas', name: 'Christmas', category: 'Product shots: General', presetId: 1, intensity: 0.78, swatchBg: '#2b3f33', swatchAccent: '#e8d7a8', mood: 'winter gift box', promptHint: 'Forest green matte wrap, soft twinkle bokeh, warm seasonal ambiance' },

	// Product shots: Fashion (4)
	{ id: 'fash-model-try-on', name: 'Model Try On', category: 'Product shots: Fashion', presetId: 0, intensity: 0.78, swatchBg: '#3f3d3b', swatchAccent: '#e8e2da', mood: 'editorial lookbook', promptHint: 'Full-frame minimalist lookbook lighting, natural posture, soft filmic depth' },
	{ id: 'fash-in-use', name: 'In Use', category: 'Product shots: Fashion', presetId: 6, intensity: 0.66, swatchBg: '#5a4e42', swatchAccent: '#eccaa3', mood: 'street daylight motion', promptHint: 'Candid golden-hour architectural street background, natural movement' },
	{ id: 'fash-flatlay', name: 'Flatlay', category: 'Product shots: Fashion', presetId: 7, intensity: 0.72, swatchBg: '#4b4844', swatchAccent: '#ded6cc', mood: 'styled wardrobe grid', promptHint: 'Crisp folded garment styling on raw linen surface with tonal accessories' },
	{ id: 'fash-christmas', name: 'Christmas', category: 'Product shots: Fashion', presetId: 1, intensity: 0.74, swatchBg: '#3b2427', swatchAccent: '#f2dec2', mood: 'winter evening party', promptHint: 'Rich velvet texture, soft warm chandelier glow, celebratory winter mood' },

	// Product shots: Amazon Product Images (4)
	{ id: 'amz-product-image', name: 'Amazon Product Image', category: 'Product shots: Amazon Product Images', presetId: 0, intensity: 0.96, swatchBg: '#eceef0', swatchAccent: '#232426', mood: 'pure white listing hero', promptHint: 'High-clarity pure neutral studio backdrop optimized for marketplace thumbnail click-through' },
	{ id: 'amz-flatlay', name: 'Flatlay', category: 'Product shots: Amazon Product Images', presetId: 0, intensity: 0.85, swatchBg: '#d8dce0', swatchAccent: '#34534d', mood: 'whats in the box', promptHint: 'Structured kit layout showing every included component clearly with subtle labels' },
	{ id: 'amz-in-use', name: 'In Use', category: 'Product shots: Amazon Product Images', presetId: 10, intensity: 0.68, swatchBg: '#4a5552', swatchAccent: '#d6e3df', mood: 'scale and usage demo', promptHint: 'Clear ergonomic scale shot demonstrating primary benefit in bright modern home' },
	{ id: 'amz-contextual', name: 'Contextual', category: 'Product shots: Amazon Product Images', presetId: 6, intensity: 0.62, swatchBg: '#5a5045', swatchAccent: '#e8d7c5', mood: 'benefit lifestyle frame', promptHint: 'Clean sunlit lifestyle setting emphasizing durability and daily ease' },

	// Product shots: Home (5)
	{ id: 'home-studio', name: 'Studio', category: 'Product shots: Home', presetId: 0, intensity: 0.86, swatchBg: '#383834', swatchAccent: '#ebe9e1', mood: 'sculptural plaster', promptHint: 'Soft plaster wall sweep, gentle north-facing daylight, calm gallery stillness' },
	{ id: 'home-flatlay', name: 'Flatlay', category: 'Product shots: Home', presetId: 5, intensity: 0.72, swatchBg: '#5b564e', swatchAccent: '#ece6da', mood: 'tactile material board', promptHint: 'Overhead interior moodboard with stone, linen, and timber texture swatches' },
	{ id: 'home-in-use', name: 'In Use', category: 'Product shots: Home', presetId: 6, intensity: 0.7, swatchBg: '#51463a', swatchAccent: '#f0cfa6', mood: 'lived-in warm table', promptHint: 'Warm afternoon dining table styling with natural ceramics and glassware' },
	{ id: 'home-contextual', name: 'Contextual', category: 'Product shots: Home', presetId: 10, intensity: 0.76, swatchBg: '#404842', swatchAccent: '#c7d3c5', mood: 'calm architectural room', promptHint: 'Curated modern living space with soft shadows and abundant negative space' },
	{ id: 'home-christmas', name: 'Christmas', category: 'Product shots: Home', presetId: 7, intensity: 0.76, swatchBg: '#392e25', swatchAccent: '#e9cea2', mood: 'hearthside winter', promptHint: 'Candlelit mantel, evergreen branches, subtle brass holiday warmth' }
];

export function findPhotoshootTemplate(idOrName: string): PhotoshootTemplate {
	const needle = idOrName.toLowerCase();
	return (
		PHOTOSHOOT_TEMPLATES.find(
			(t) => t.id.toLowerCase() === needle || t.name.toLowerCase() === needle
		) ?? PHOTOSHOOT_TEMPLATES[0]
	);
}
