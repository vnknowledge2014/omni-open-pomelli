(() => {
	window.Scenes = window.Scenes || {};
	window.Scenes['exhibit'] = (root, opts = {}) =>
		window.Stage.scene(root, {
			hold: opts.hold ?? 2,
			scrub: true,
			phone: 'rest',
			beats: 3,
			build(tl, { q }) {
				const img = q('.exhibit-frame img')[0];
				const top = q('.exhibit-half-top')[0];
				const bot = q('.exhibit-half-bottom')[0];
				const cap = q('.exhibit-caption')[0];

				if (top) {
					tl.fromTo(top, { y: 18, opacity: 1 }, { y: 0, opacity: 1, duration: 0.25 }, 0);
				}
				if (img) {
					// Three distances inside one frame: whole -> 1.45x -> 1.95x
					tl.fromTo(img, { scale: 1.0, transformOrigin: '50% 42%' }, { scale: 1.45, transformOrigin: '48% 58%', duration: 0.48 }, 0.0)
						.to(img, { scale: 1.95, transformOrigin: '56% 48%', duration: 0.48 }, 0.48);
				}
				if (bot) {
					tl.fromTo(bot, { y: 28, opacity: 0 }, { y: 0, opacity: 1, duration: 0.25 }, 0.28);
				}
				if (cap) {
					tl.fromTo(cap, { x: 20, opacity: 0 }, { x: 0, opacity: 1, duration: 0.25 }, 0.5);
				}
			}
		});
})();
