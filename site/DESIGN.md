# Omni Open Pomelli Design System

## Overview
- Archetype: Printed annual (`editorial-report`, seed `1360867657`).
- Tone: Calm white ground paired with solid poster blocks (`#2436ff`, `#ff3b1f`, `#0a0a0a`).
- Anchor: Real Google Pomelli parity screenshots and studio photography.

## Colors
- Light: canvas `#ffffff`, surface `#f3f3f3`, ink `#0a0a0a`, ink-2 `#555555`, accent `#2436ff`, ok `#0f6b3d`, warn `#8a4b00`
- Dark: canvas `#0a0a0a`, surface `#151517`, ink `#f5f5f5`, ink-2 `#c4c4c4`, accent `#6e85ff`, ok `#34d399`, warn `#f08a59`
- Poster fields: red `#ff3b1f` (ink `#0a0a0a`), navy `#050a5c` (ink `#ffffff`).

## Typography
- Display & body: `Switzer` (`400`, `500`, `600`, `display=swap`), sans fallback.
- Scale: `13px` small, `17px` body, `22px` lead, `48px` section head, `clamp(52px,6.2vw,96px)` display.
- Tracking: `-0.04em` display (`0.95` leading); `-0.005em` body (`1.5` leading, `45–70ch`).
- Monospace: strictly `<code>`/`<pre>` and tabular telemetry.

## Layout
- 4px base grid; fixed `42%` vertical axis on desktop (`>=960px`).
- Outer margins: `48px` desktop, `24px` tablet, `20px` mobile.
- Breakpoints: `1440px`, `768px`, `390px` (collapses axis to left edge, zero overflow).
- Tap targets: `>=44px` height on all interactive controls.

## Elevation & Depth
- Flat tonal steps (`#ffffff` / `#f3f3f3` / `#0a0a0a` / `#151517`).
- Zero resting shadows, glows, gradients, or backdrop blur.
- Hairlines only inside `<table>`, inputs, and `data-ui` frames.

## Shapes
- Sharp editorial corners: `0px` buttons, bands, mosaics, poster tiles.
- Diagram nodes: `4px` radius (`r=8` orthogonal connector elbows).

## Components
- Plain nav: wordmark left, 4 axis links, locale switcher, one `#2436ff` CTA.
- Interactive 1:1 parity slider (`data-ui`), orthogonal GAP SVG, proportional timing bar.
- Borderless semantic proof table; full-bleed FAQ bands (always visible).

## Motion & Game-Feel
- Compositor-only `transform` and `opacity`; hero masked line reveal (900ms).
- Scroll entrances trigger once; mosaic drift has WCAG Pause/Resume button.
- Full static fallback under `prefers-reduced-motion: reduce`.

## Do's and Don'ts
- Do cap headlines at `<=2` lines across all widths.
- Do use `1.75px` `currentColor` inline SVGs only (zero OS emoji).
- Don't use eyebrow chips, `01/02/03` labels, gradients, or fake metrics.
- Don't use monospace as blanket body copy.
