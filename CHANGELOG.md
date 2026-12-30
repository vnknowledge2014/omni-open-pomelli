# Changelog

All notable changes to **Omni Open Pomelli** are documented here.

## [v0.2.0] - 2026-12-30

### Added
- **Native GraphProtocol (`GAP v2.2.0`) Rust Backend (`pomelli-gap`)**: Single binary (`#![forbid(unsafe_code)]`, strict clippy) serving the Svelte 5 static SPA alongside GAP-QL (`/graphql`), AG-UI v1.0 SSE (`/ag-ui`), MCP (`/mcp`), A2A v1.0 (`/.well-known/agent-card.json`, `/a2a`), `0600` UDS peer socket (`unix://~/.gap/run/pomelli.sock`), `serve-stdio`, and `doctor` — replacing Node.js and legacy `/api/*` REST routes completely.
- **54 Typed Operations & Security Invariants**: Deterministic Cedar policies (`policies/pomelli.cedar`), `<gap:untrusted>` spotlighting on crawled web HTML, BLAKE3-chained audit trail, W3C VC v2.0 execution receipts, Saga `@compensate` undo, `Idempotency-Key` replay cache, and `IRREVERSIBLE` approval guard.
- **Offline Local Whisper STT (`Query.transcribeAudio`)**: Seamless `MediaRecorder` → local Whisper fallback when Web Speech encounters `network` or `service-not-allowed` errors (works out of the box in Omni Browser).
- **Calibrated System-1 Routing**: Loopback `OllamaS1Bridge` exposing `laya:322m-multilingual-bf16` for native `Query.gap.decide`; switched `brand_safe` and `ready_for_campaigns` to calibrated `choice` questions with dynamic severity chips (`>=70%` green, `40–69%` amber, `<40%` red).
- **4-Language Localization (`EN` / `VI` / `CN` / `JP`)**: Full dictionary parity across all UI routes, locale switcher popover, speech recognition language binding, and Agent context.
- **11-Stop Spotlight Tour & 10-Stage Live E2E Campaign Lab**: Interactive walkthrough (`Shift+?`) covering 100% of studios plus a zero-mock end-to-end sandbox (`Kuroba Roastery`) verifying Brand DNA, Catalog/Assets, Unslop Campaign, 6/43 Photoshoot, Promo Video + 4 exports, Brand Book, Website, Growth SEO/CRO/Compliance, AG-UI SSE, and native GAP proofs with 1-click cleanup.
- **GitHub Pages Product Website & CI/CD**: Editorial printed-annual product site (`site/`) with interactive 1:1 visual parity slider, orthogonal GAP SVG diagram, 4-stage timing bar, `DESIGN.md`, `llms.txt`, and GitHub Actions workflows for CI, Pages deployment, and tagged multi-platform releases.

### Fixed
- Kept `/campaigns` composer toolbar on a single crisp row (`maxPillTopDelta: 0`) when Product, Aspect Ratio, and Copywriting Framework pills are active.
- Fixed toast severity icons and colors (`success`, `info`, `warning`, `error`).
- Fixed duplicate Svelte `#each` keys on concurrent GAP execution receipts using monotonic `receiptSeq` and reading GAP v2.2.0 `receiptId` / `planHash` / `receiptStatus` fields.
