# DESIGN.md — Omni Open Pomelli

## Overview
Obsidian cinema showcase for Omni Open Pomelli: a 1:1 open-source rebuild of Google Labs Pomelli in native Rust on GraphProtocol (GAP v2.2.0), pairing a 26s launch keynote film and 40s feature walkthrough with live 1:1 parity proof.

## Colors
- Light: canvas `#ffffff`, surface `#f3f3f3`, ink `#0a0d14`, muted `#525a6a`, accent `#1d4ed8`, accent-ink `#ffffff`
- Dark: canvas `#0a0d14`, surface `#131824`, ink `#e9edf3`, muted `#939db0`, accent `#5a9bfc`, accent-ink `#0a0d14`

All text pairs exceed 6.2:1 contrast against their backgrounds (WCAG AA/AAA).

## Typography
- Display & Body: `TikTok Sans` (`wdth` 75..150, weights 400..800).
- Code only: `ui-monospace`, SFMono-Regular, Menlo, Consolas.
- Scale (5 steps): `14px` small, `18px` body, `24px` lead, `36px` head, `clamp(44px, 5.6vw, 80px)` display.

## Layout
- Full-bleed `#0a0d14` cinema ground across hero, demo, exhibit, parity, architecture, features, proof, and FAQ; single `#5a9bfc` launch CTA band.
- Equal outer margins (`48px` desktop, `24px` tablet, `20px` mobile); max prose measure `58ch`.

## Elevation
- Strictly flat tone shifts (`#0a0d14`, `#131824`, `#1a2132`). Zero resting box shadows, zero blur glass, zero 1px hairline boxes outside `[data-ui]`.

## Shapes
- Sharp `0px` square geometry on buttons, tabs, frames, and controls; minimum `44px` tap target everywhere.
- Focus ring: `3px solid #5a9bfc`, offset `3px` (`#0a0d14` inside CTA band).

## Components
- Sticky 64px top rail with 4 links, `EN/VI/CN/JP` switcher, and single primary CTA.
- Hero keynote `<video>` (eager poster, Sound/Pause controls) and lazy demo `<video>` with 5-chapter seek bar.
- Pinned studio exhibit (`Stage.scene`), 1:1 parity slider, Call & Response column, orthogonal GAP v2.2.0 SVG, Studio Composer panel with margin notes, open FAQ table, and interactive launch configurator.

## Motion
- `prefers-reduced-motion` pauses autoplay video and switches pinned scenes to static `.is-rest` layout.
- Scroll reveals and GSAP exhibit animate `transform` and `opacity` only.

## Do's and Don'ts
- Do keep every heading within 2 lines at `1440`, `768`, and `390` px.
- Do ship VTT captions on every video and `<title>`/`<desc>` on every SVG.
- Don't use gradients, UI emojis, eyebrow pills, `01/02/03` counters, or monospace outside code blocks.
