# Pomelli Open — REA Evidence & Finding Ledger

This ledger follows the `morluto/rea` (`rea-agents@7.2.0`) evidence discipline: every claim is explicitly labeled as **Observed**, **Inferred**, or **Design Choice / Unknown**.

## Primary Machine-Verifiable REA Evidence
- **Target**: `https://labs.google.com/pomelli/about/`
- **Bundle**: `rea-evidence/pomelli-about-evidence.json` (665,939 bytes)
- **Parent Evidence ID**: `ev_e3e9ccf9d24b3e3c0de2474815cd2138f75cddb52bce103ab862ba318bbb4578`
- **Summary View ID**: `ev_6fae4765606f23ae99dd2375315fe4bc59103c8d98149577bfa8fc363c08cdea`
- **Environment**: Chromium `159.0.8154.113` (launched headless, provider-owned, cleaned up cleanly)
- **Captured Accessibility Tree SHA-256**: `dc2fe67045a8baae968d11c9573b5716c6f280f607763a8a65acef647bb5fe24`
- **Captured Transactions**: 55 network transactions across 13 origins (49 `2xx`, 2 `3xx`, 3 failed, 1 unfinished; `request_body`/`response_body`/`header_values` omitted by default for privacy)

## Observed Facts (REA Controlled Replay + Authenticated Browser Inspection)
1. **Frontend Architecture**: Angular (`ng-version="0.0.0-PLACEHOLDER"`, `<router-outlet>`) + Angular Material 3 / GM3 (`--mat-sys-*` & `--gm3-sys-color-*` tokens). Stylesheets: `sage%2Fapp/app.css`, `sage%2Fapp/theme.css`, `foundry_about%2Fapp/app.css`.
2. **Backend RPC Surface** (origin + pathname only, no credentials retained):
   - `POST https://labssage-pa.clients6.google.com/$rpc/google.internal.labs.sage.v1.LabsSageService/GetBusiness`
   - `POST https://labssage-pa.clients6.google.com/$rpc/google.internal.labs.sage.v1.LabsSageService/ListBusinessItems`
   - `POST https://labssage-pa.clients6.google.com/$rpc/google.internal.labs.sage.v1.LabsSageService/UpdateAccountSettings`
   - `POST https://labssage-pa.clients6.google.com/$rpc/google.internal.labs.sage.v1.LabsSageService/ListGbpListings`
3. **Typography & Icons**:
   - Editorial display headings: `Playfair Display` (italic serif, `160px` desktop hero wordmark with `-8px` letter spacing)
   - UI & Body: `Google Sans Flex`, `Google Sans Text`
   - Brand Specimen fonts preloaded: `Inter`, `Cormorant Garamond`, `Playfair Display`, `Space Mono`, `Lora`, `DM Sans`, `DM Serif Display`, `Plus Jakarta Sans`, `Oswald`, `Lato`
   - Icon sets: `Material Symbols Outlined` & `Google Symbols`
4. **GM3 / Sage-Lime Visual Tokens**:
   - Landing hero background: deep warm olive-black `#181c04`
   - Workspace background: `--gm3-sys-color-background: #131314`
   - Surface container high: `--gm3-sys-color-surface-container-high: #282a2c`
   - Primary signature accent (olive-lime CTA pill & active nav tile): ~`#c5d18c`
   - Text tokens: `--gm3-sys-color-on-surface: #e3e3e3`, `--gm3-sys-color-on-surface-variant: #c4c7c5`, `--gm3-sys-color-outline: #8e918f`
   - Pomelli Agent emerald bottom glow over dark card
5. **Routes & Modules Observed**:
   - `/pomelli/about/` — Public landing page with organic masked collage cards, `Pomelli` wordmark, subtitle, `Let's get started` pill CTA, YouTube embed, Google footer.
   - `/u/0/pomelli/onboarding` — `Things to Know` modal -> `Stay Connected` modal -> `Welcome to Pomelli` (5 numbered cards) -> `Enter your website` (`No website yet?` / `Continue`) -> `Generating your Business Profile` (3 stages: `Analyzing your website`, `Determining your visual aesthetic`, `Summarizing your business`).
   - `/u/0/pomelli/review` — Two-tab Business Profile Review (`Brand overview` & `Business details`), `Choose model preferences` banner, `100% complete` progress bar + `Let's go` -> `"Your Business Profile is ready"` 4-card modal, docked right-hand `Pomelli Agent` panel.
   - `/u/0/pomelli/bdna`, `/bdna/catalog`, `/bdna/assets` — Full Business Profile overview, Product/Service Catalog (`Add from Url`, `Add from scratch`), Assets library (`Try Photoshoot`, `Upload images`, `Add from URL`, `Add from Drive`).
   - `/u/0/pomelli/campaigns` — Prompt composer (`Product`, `Images`, `Aspect Ratio`: `9:16`, `1:1`, `4:5`, `Generate Brief`) + 3 AI suggestions based on Business Profile.
   - `/u/0/pomelli/photoshoot` — 2-mode landing (`Create a product photoshoot`, `Generate or edit an image`), 2-step guided flow (`Step 1: Choose Product Image`, `Step 2: Choose Templates` up to 6/6), **43 curated templates across 7 categories**, 5 aspect ratios (`9:16`, `1:1`, `4:5`, `16:9`, `4:1`), flexible 4-variation editor.
   - `/u/0/pomelli/video` — 4 promo video modes: `Animation` (8s), `Narrative` (20-30s, 4 presets, 500-char box, 5 image slots), `Demo` (10s, music & captions toggles, model preferences), `Supercut` (30s/1m/2m, 5 video slots, music & captions toggles).
   - `/u/0/pomelli/brand-book` — 2-step setup modal (`Choose a Brand Book cover`, `Confirm your images` 3–7), `Brand Book not published` crimson badge + `Publish` switch, **5 sections** (`01 Brand Overview`, `02. Brand Logo` clear space `20 px` / min width `0.83 inch / 80 px`, `03 Typography`, `04. Color Palette` Hex/RGB/CMYK/HSL, `05. Brand Voice`), `Edit` menu, `Download PDF`, `Open in New Tab`.
   - `/u/0/pomelli/website` — Auto-generated V1 branded site preview, `Your website is not published` badge + `Publish` switch, `Delete version`, `Share`, version history strip (`Regenerate`, `V1`), `Preview in New Tab`, right-hand `Edit` drawer (`Your Prompt`, `Edit Website`, `Edit Business Profile`).

## Inferred / Unknown / Reconstruction Design Choices
- **Server-side prompts & proprietary Google models** (Imagen/Veo/Gemini internal RPC payloads): **Unknown** — not exposed in client bundles or controlled replay.
- **Reconstruction Stack Choice**: Rebuilt in **Svelte 5 + SvelteKit 2 + TypeScript + Effect-TS + Rust WASM + SQLite (`node:sqlite`)** per user specification.
- **Multi-Provider & System-1 Extensions** (not in Google Pomelli):
  - Pluggable Provider & Gateway Hub (15 built-in presets: Ollama local/`:cloud`, Ollama System-1, Anthropic, Google Gemini/Imagen/Veo, Google Gemini Decision 1/2, OpenAI/ChatGPT, DeepSeek, MiniMax, GLM, 9Router, LiteLLM, OpenRouter, TypeSafe Jev/OpenJev, Rust WASM Studio, ComfyUI + custom gateways).
  - Local-first test defaults: `gemma4:31b-cloud` (System-2 LLM & Vision) + `laya:322m-multilingual-bf16` (System-1 calibrated `choice`/`noul`/`score` via `/v1/systemone`).
  - Client/Server Rust WASM compute engine (`static/wasm/pomelli_wasm.wasm`, 38 KB): k-means++ palette extraction, WCAG 2.1 contrast & accessible ink picker, RGB→HSL/CMYK converter, 11 Photoshoot pixel filter pipelines, deterministic non-overlapping `Fix layout` solver.
  - Multi-business profile switcher (enhancement beyond Pomelli's single active profile).
  - Real offline HTML5 Canvas + `MediaRecorder` + WebAudio `.webm` promo video export when using local WASM Studio.

## Post-Overhaul Rebuilt Verification (REA v2 + Growth Extensions)
- **Target**: `http://127.0.0.1:4173/` (post 1:1 UI/UX Overhaul & 4-Repo Growth Integration)
- **Bundle**: `rea-evidence/rebuilt-pomelli-v2-evidence.json`
- **Parent Evidence ID**: `ev_7849e1eef89f5d34c614dfdc1a888da5129de75f7939fc8a9a628e2fa627900d`
- **Summary View ID**: `ev_fcfc297d5c5b64db2273931e9627052628c9ed4c6f6587b52ced08afeba823df`
- **Interactive 1:1 Parity Audit**: Available directly inside the app via `⋮` More -> `REA Evidence Ledger` -> `1:1 Visual Parity Audit` (side-by-side slider across 9 screens + GM3 token delta table + Feature Parity Matrix).
- **Integrated Open Skill Packs (Extensions Beyond Google Pomelli)**:
  - `coreyhaines31/marketingskills` — PAS conversion, Ad Creative Testing Matrix, CRO copy audit & A/B hypotheses (`/campaigns`, `/growth`).
  - `Illyism/seo-skills` — Technical SEO & GEO/AEO citability audit, `unslop-seo` AI-tell detector, JSON-LD (`Organization` / `Product` / `FAQPage`) & `llms.txt` (`/growth`, `/website`).
  - `vargHQ/skills` — 6 `product-video-hooks`, 4 WCAG `caption-styles`, SRT/VTT subtitle export, FFmpeg 9:16 CLI recipe & 21-rule AI Ad Compliance pre-flight (`/video`, `/growth`).
  - `zhuyansen/awesome-claude-video-skills` — 5 code-first motion styles & Remotion TSX composition generator (`/video`, `/growth`).
