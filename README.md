# Omni Open Pomelli

[![CI](https://github.com/vnknowledge2014/omni-open-pomelli/actions/workflows/ci.yml/badge.svg)](https://github.com/vnknowledge2014/omni-open-pomelli/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/vnknowledge2014/omni-open-pomelli?display_name=tag)](https://github.com/vnknowledge2014/omni-open-pomelli/releases)
[![Pages](https://img.shields.io/badge/site-GitHub%20Pages-2436ff)](https://vnknowledge2014.github.io/omni-open-pomelli/)
[![License](https://img.shields.io/badge/license-Apache--2.0-0a0a0a)](LICENSE)

1:1 open-source rebuild of Google Labs **Pomelli** running **natively on GraphProtocol (`GAP v2.2.0`)** as a single Rust binary (`pomelli-gap`) serving a compiled **Svelte 5 static SPA** (`@sveltejs/adapter-static`) and a **Rust WASM** visual/layout engine (`pomelli_wasm`) — with **zero Node.js runtime** and **zero legacy `/api/*` REST routes**.

- **Website & 1:1 Parity Showcase**: https://vnknowledge2014.github.io/omni-open-pomelli/
- **Releases & Downloads**: https://github.com/vnknowledge2014/omni-open-pomelli/releases
- **Changelog**: [CHANGELOG.md](CHANGELOG.md)
- **Offline Whisper STT**: Automatic local dictation fallback via `Query.transcribeAudio` (works in Omni Browser).
- **4 Languages + Guided Tour**: Full `EN` / `VI` / `CN` / `JP` UI + 11-stop Spotlight Tour & 10-stage Live E2E Campaign Lab (`Shift+?`).
- **CI/CD Note**: Frontend/WASM/Pages/SPA release jobs run without secrets. While `vnknowledge2014/GraphProtocol` is private, add a repository secret named `GRAPHPROTOCOL_TOKEN` (read access) to enable Linux & macOS Rust binary builds in GitHub Actions.

## Highlights

- **1:1 Google Pomelli Core Parity (9 routes)**:
  - Business DNA Profile (`/bdna`), Catalog (`/bdna/catalog`), and Asset Library (`/bdna/assets`)
  - Campaigns Studio (`/campaigns`) with 3 editorial suggestions & 4 layouts
  - Photoshoot Studio (`/photoshoot`) with **43 templates across 7 categories**
  - Promo Video Studio (`/video`) with **4 modes** (Animation, Narrative, Demo, Supercut), SRT/VTT/FFmpeg/Remotion exports
  - 5-section Brand Book (`/brand-book`) and Website Builder (`/website`) with auto-SEO injection
  - Built-in **1:1 Parity Audit, REA Finding Ledger & GAP v2.2.0 Native** inspector modal
- **Growth & SEO Studio (`/growth`)**:
  - Technical SEO & GEO audit (`JSON-LD`, `llms.txt`, Unslop voice checks)
  - CRO & 4-platform Ad Copy Testing Pack
  - Deterministic AI Ad Compliance rule engine (21 rules across TikTok Shop, Meta, YouTube, etc.)
- **Multi-Provider AI & System-1 Hub (15 seeded providers)**:
  - Ollama local & cloud (default chat/vision: `gemma4:31b-cloud`)
  - System-1 calibrated decision router via `OllamaS1Bridge` (default: `laya:322m-multilingual-bf16`)
  - Anthropic, Google Gemini, OpenAI, DeepSeek, Minimax, GLM, 9Router, LiteLLM, OpenRouter, ComfyUI, Imagen, and `$0` WASM Studio fallback
- **Native GraphProtocol (`GAP v2.2.0`) Architecture**:
  - `#![forbid(unsafe_code)]`, `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`
  - **54 typed GAP-QL operations** with `@sideEffect` / `@compensate` Saga undo, `Idempotency-Key`, and `dry_run`
  - Deterministic Cedar authorization (`policies/pomelli.cedar`), `<gap:untrusted>` spotlighting on crawled web content, BLAKE3-chained audit trail, and W3C VC v2.0 execution receipts

## Quickstart

### 1. Build the Svelte 5 static SPA & WASM engine

```bash
pnpm install
pnpm build
pnpm wasm:test
```

### 2. Build & run the native Rust `pomelli-gap` gateway

```bash
cd pomelli-gap
cargo build --release
cd ..

./pomelli-gap/target/release/pomelli-gap serve \
  --listen 127.0.0.1:4173 \
  --web-dir ./build \
  --db ./data/pomelli.db \
  --state-dir ./.gap-state \
  --project-root . \
  --uds ~/.gap/run/pomelli.sock
```

### 3. Verify & test

```bash
# Health / config / Cedar / SQLite / Ollama diagnostics
./pomelli-gap/target/release/pomelli-gap doctor --web-dir ./build --db ./data/pomelli.db

# Rust integration suite (GAP-QL, MCP, A2A, AG-UI SSE, UDS 0600, SPA fallback)
cd pomelli-gap && cargo test

# Live frontend + GAP gateway tests
POMELLI_GAP_URL=http://127.0.0.1:4173 pnpm test

# Validate standalone gap.toml descriptor
gap config check gap.toml
```

## Native GAP v2.2.0 Endpoints

| Protocol | Endpoint |
| --- | --- |
| Static SPA & Health | `http://127.0.0.1:4173/` · `/healthz` |
| GAP-QL (GraphQL + Receipts) | `POST http://127.0.0.1:4173/graphql` |
| AG-UI v1.0 (SSE streaming) | `POST http://127.0.0.1:4173/ag-ui` · `GET /ag-ui/capabilities` |
| MCP | `POST http://127.0.0.1:4173/mcp` |
| A2A v1.0 | `GET /.well-known/agent-card.json` · `POST /a2a` |
| NGC Peer UDS (`0600`) | `unix:///Users/<you>/.gap/run/pomelli.sock` |

### Supergraph Federation Snippet

Mount `pomelli` as a local peer branch inside an external `gap.toml`:

```toml
[[branches]]
id = "pomelli"
protocol = "peer"
trust = "T1"

[branches.peer]
transport = "unix"
endpoint = "unix:///Users/<you>/.gap/run/pomelli.sock"
```

## License

Licensed under the [Apache License 2.0](LICENSE).
