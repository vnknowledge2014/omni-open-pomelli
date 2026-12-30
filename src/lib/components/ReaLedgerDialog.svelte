<script lang="ts">
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import type { A2aAgentCard, McpToolDefinition } from '$lib/gap/sdk/types';

	interface ParityScreen {
		id: string;
		label: string;
		route: string;
		origImage: string;
		rebuiltImage: string;
		status: string;
		notes: string;
		origReady: boolean;
		rebuiltReady: boolean;
	}

	interface ParityData {
		summary: {
			coreRoutes: number;
			photoshootTemplates: number;
			photoshootCategories: number;
			videoModes: number;
			brandBookSections: number;
			seededProviders: number;
			growthSkillPacks: number;
			verifiedScreens: number;
			totalScreens: number;
		};
		screens: ParityScreen[];
		cssTokens: Array<{ token: string; original: string; rebuilt: string; delta: string }>;
		featureMatrix: Array<{ feature: string; category: string; status: string; detail: string }>;
	}

	let dialogEl = $state<HTMLDialogElement | null>(null);
	let activeTab = $state<'parity' | 'ledger' | 'gap'>('parity');
	let ledger = $state('');
	let loading = $state(false);
	let parentId = $state('');
	let parity = $state<ParityData | null>(null);
	let agentCard = $state<A2aAgentCard | null>(null);
	let mcpTools = $state<McpToolDefinition[]>([]);
	let auditRows = $state<Array<{ seq: number; action: string; resource: string; decision: string; hash: string; timestamp: string }>>([]);
	let selectedScreenId = $state('campaigns');
	let sliderPct = $state(50);

	const selectedScreen = $derived(
		parity?.screens.find((s) => s.id === selectedScreenId) ?? parity?.screens[0] ?? null
	);

	$effect(() => {
		if (!dialogEl) return;
		const cleanup = attachDialogLightDismiss(dialogEl);
		if (appState.reaModalOpen && !dialogEl.open) {
			activeTab = appState.reaModalTab;
			dialogEl.showModal();
			load();
		} else if (!appState.reaModalOpen && dialogEl.open) {
			dialogEl.close();
		}
		return cleanup;
	});

	async function load() {
		loading = true;
		try {
			const [ledData, parData, cardData, toolsData, auditData] = await Promise.all([
				pomelliGap.getReaLedger().catch(() => ({ ledger: '', summary: null })),
				pomelliGap.getReaParity<ParityData>().catch(() => null),
				pomelliGap.getAgentCard().catch(() => null),
				pomelliGap.listMcpTools().catch(() => []),
				pomelliGap.getAuditTrail(20).catch(() => []),
				appState.refreshGapStatus()
			]);
			ledger = ledData.ledger ?? '';
			const sum = (ledData.summary as { summary?: { normalized_result?: { parent_evidence_id?: string } } } | null);
			parentId = sum?.summary?.normalized_result?.parent_evidence_id ?? '';
			if (parData && Array.isArray(parData.screens)) parity = parData;
			agentCard = cardData;
			mcpTools = toolsData;
			auditRows = auditData;
		} finally {
			loading = false;
		}
	}
</script>

<dialog
	bind:this={dialogEl}
	class="pomelli-dialog wide"
	closedby="any"
	aria-labelledby="rea-title"
	onclose={() => (appState.reaModalOpen = false)}
>
	<div class="rea-head">
		<div>
			<h2 id="rea-title" class="pomelli-heading" style="font-size:24px;">{t('dialog.reaTitle')}</h2>
			{#if parentId}
				<div class="chip chip-lime ev-chip">
					Evidence ID: {parentId}
				</div>
			{/if}
		</div>
		<button type="button" class="btn-icon" aria-label="Close" onclick={() => (appState.reaModalOpen = false)}>
			<span class="material-symbols-outlined">close</span>
		</button>
	</div>

	<div class="rea-tabs" role="tablist" aria-label="Parity and evidence views">
		<button
			type="button"
			role="tab"
			aria-selected={activeTab === 'parity'}
			class={['rea-tab', activeTab === 'parity' && 'active']}
			onclick={() => (activeTab = 'parity')}
		>
			<span class="material-symbols-outlined" style="font-size:16px;">compare</span>
			{t('dialog.tabParity')}
		</button>
		<button
			type="button"
			role="tab"
			aria-selected={activeTab === 'ledger'}
			class={['rea-tab', activeTab === 'ledger' && 'active']}
			onclick={() => (activeTab = 'ledger')}
		>
			<span class="material-symbols-outlined" style="font-size:16px;">fact_check</span>
			{t('dialog.tabLedger')}
		</button>
		<button
			type="button"
			role="tab"
			aria-selected={activeTab === 'gap'}
			class={['rea-tab', activeTab === 'gap' && 'active']}
			onclick={() => (activeTab = 'gap')}
		>
			<span class="material-symbols-outlined" style="font-size:16px;">hub</span>
			{t('dialog.tabGap')}
		</button>
	</div>

	<div class="rea-body">
		{#if loading && !parity}
			<div class="loading-row"><span class="spinner"></span> Loading REA evidence &amp; parity audit...</div>
		{:else if activeTab === 'parity' && parity}
			<div class="kpi-strip">
				<div class="kpi-card">
					<strong>{parity.summary.coreRoutes}/{parity.summary.coreRoutes}</strong>
					<span>Core Routes</span>
				</div>
				<div class="kpi-card">
					<strong>{parity.summary.photoshootTemplates}</strong>
					<span>Photoshoot Styles</span>
				</div>
				<div class="kpi-card">
					<strong>{parity.summary.videoModes}</strong>
					<span>Video Modes</span>
				</div>
				<div class="kpi-card">
					<strong>{parity.summary.brandBookSections}</strong>
					<span>Brand Book Secs</span>
				</div>
				<div class="kpi-card accent">
					<strong>{parity.summary.seededProviders}</strong>
					<span>AI Providers</span>
				</div>
				<div class="kpi-card accent">
					<strong>{parity.summary.growthSkillPacks}</strong>
					<span>Growth Skill Packs</span>
				</div>
			</div>

			<div class="screen-pills" role="tablist" aria-label="Screens to compare">
				{#each parity.screens as scr (scr.id)}
					<button
						type="button"
						class={['scr-pill', selectedScreen?.id === scr.id && 'active']}
						onclick={() => (selectedScreenId = scr.id)}
					>
						{scr.label}
					</button>
				{/each}
			</div>

			{#if selectedScreen}
				<div class="compare-card">
					<div class="compare-meta">
						<div>
							<strong>{selectedScreen.label}</strong>
							<span class="route-tag">{selectedScreen.route}</span>
							<span class="chip chip-success" style="font-size:11px; padding:2px 9px;">{selectedScreen.status}</span>
						</div>
						<span class="drag-hint">Drag slider to compare Original vs Pomelli Open</span>
					</div>
					<p class="compare-notes">{selectedScreen.notes}</p>

					{#if selectedScreen.origReady && selectedScreen.rebuiltReady}
						<div class="slider-stage">
							<img
								src={selectedScreen.rebuiltImage}
								alt="Pomelli Open {selectedScreen.label}"
								class="compare-img base"
							/>
							<div class="overlay-clip" style="clip-path: inset(0 {100 - sliderPct}% 0 0);">
								<img
									src={selectedScreen.origImage}
									alt="Google Pomelli Original {selectedScreen.label}"
									class="compare-img"
								/>
							</div>
							<div class="divider-line" style="left:{sliderPct}%;">
								<span class="divider-knob">
									<span class="material-symbols-outlined" style="font-size:16px;">code</span>
								</span>
							</div>
							<span class="side-badge left">Google Pomelli (Original)</span>
							<span class="side-badge right">Pomelli Open (Rebuilt)</span>
							<input
								type="range"
								min="0"
								max="100"
								bind:value={sliderPct}
								class="slider-input"
								aria-label="Compare original and rebuilt {selectedScreen.label}"
							/>
						</div>
					{:else}
						<div class="missing-shot">
							Comparison snapshot pending refresh for <code>{selectedScreen.route}</code>.
						</div>
					{/if}
				</div>
			{/if}

			<div class="tables-grid">
				<div class="table-box">
					<h3>GM3 Design Token Parity</h3>
					<table>
						<thead>
							<tr><th>Token</th><th>Original</th><th>Rebuilt</th><th>Delta</th></tr>
						</thead>
						<tbody>
							{#each parity.cssTokens as t (t.token)}
								<tr>
									<td>{t.token}</td>
									<td><code>{t.original}</code></td>
									<td><code>{t.rebuilt}</code></td>
									<td class="ok-cell">{t.delta}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>

				<div class="table-box">
					<h3>Feature Parity &amp; Extensions Matrix</h3>
					<table>
						<thead>
							<tr><th>Capability</th><th>Status</th><th>Evidence</th></tr>
						</thead>
						<tbody>
							{#each parity.featureMatrix as row (row.feature)}
								<tr>
									<td>
										<strong>{row.feature}</strong>
										<div class="sub-cat">{row.category}</div>
									</td>
									<td>
										<span class={['status-tag', row.status === 'Extended' ? 'ext' : row.status === 'Local Equivalent' ? 'loc' : 'ok']}>
											{row.status}
										</span>
									</td>
									<td class="detail-cell">{row.detail}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</div>
		{:else if activeTab === 'gap'}
			<div class="kpi-strip">
				<div class="kpi-card accent">
					<strong>{appState.gapStatus?.gapVersion || '2.2.0'}</strong>
					<span>GAP Version</span>
				</div>
				<div class="kpi-card">
					<strong>{appState.gapStatus?.snapshotGeneration ?? 1}</strong>
					<span>Snapshot Gen</span>
				</div>
				<div class="kpi-card">
					<strong>{appState.gapStatus?.operationsCount ?? 53}</strong>
					<span>Typed Ops</span>
				</div>
				<div class="kpi-card">
					<strong>{mcpTools.length}</strong>
					<span>MCP Tools</span>
				</div>
				<div class="kpi-card">
					<strong>{appState.gapStatus?.safetyProfile || 'Standard'}</strong>
					<span>Cedar Policy</span>
				</div>
				<div class="kpi-card">
					<strong>{appState.gapStatus?.usingS1 ? 'Live S1' : 'Baseline'}</strong>
					<span>{appState.gapStatus?.s1Router || 'laya'}</span>
				</div>
			</div>
			<div class="table-box">
				<h3>Active Native Endpoints &amp; Peer Federation</h3>
				<table>
					<tbody>
						<tr><td><strong>Branch ID</strong></td><td><code>{appState.gapStatus?.branchId || 'pomelli'}</code></td></tr>
						<tr><td><strong>UDS Peer Socket</strong></td><td><code>{appState.gapStatus?.udsSocket || 'unix://~/.gap/run/pomelli.sock'}</code></td></tr>
						<tr><td><strong>Protocols</strong></td><td><code>{(appState.gapStatus?.protocols || ['GAP-QL', 'MCP', 'A2A v1.0', 'AG-UI v1.0', 'NGC-UDS', 'W3C-VC-v2']).join(' · ')}</code></td></tr>
						<tr><td><strong>A2A AgentCard</strong></td><td><code>{agentCard?.name || 'Ready'} · /.well-known/agent-card.json</code></td></tr>
						<tr><td><strong>MCP Tools</strong></td><td><code>{mcpTools.map((t) => t.name).join(', ') || 'gap_search, gap_describe, gap_query'}</code></td></tr>
					</tbody>
				</table>
			</div>
			<div class="table-box">
				<h3>Recent W3C / BLAKE3 Execution Receipts ({appState.recentReceipts.length})</h3>
				{#if appState.recentReceipts.length === 0}
					<p class="compare-notes">Perform any query or mutation to capture signed execution receipts.</p>
				{:else}
					<table>
						<thead><tr><th>Operation</th><th>Issuer</th><th>Audit Hash</th><th>Time</th></tr></thead>
						<tbody>
							{#each appState.recentReceipts.slice(0, 12) as r, i (`${r.id}-${i}`)}
								<tr>
									<td><strong>{r.operation}</strong></td>
									<td><code>{r.issuer || 'pomelli-gap'}</code></td>
									<td><code>{r.auditHash.slice(0, 16)}…</code></td>
									<td class="detail-cell">{r.timestamp.slice(11, 19)}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</div>
			{#if auditRows.length > 0}
				<div class="table-box">
					<h3>BLAKE3-Chained Audit Trail ({auditRows.length})</h3>
					<table>
						<thead><tr><th>Seq</th><th>Action</th><th>Decision</th><th>Hash</th></tr></thead>
						<tbody>
							{#each auditRows.slice(0, 10) as row (row.seq)}
								<tr>
									<td>{row.seq}</td>
									<td><strong>{row.action}</strong></td>
									<td class="ok-cell">{row.decision}</td>
									<td><code>{row.hash.slice(0, 16)}…</code></td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		{:else}
			<pre class="ledger-pre">{ledger}</pre>
		{/if}
	</div>
</dialog>

<style>
	.rea-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 20px 26px 12px;
		flex-shrink: 0;
	}
	.ev-chip {
		margin-top: 6px;
		font-family: var(--font-mono);
		font-size: 11px;
	}
	.rea-tabs {
		display: flex;
		gap: 8px;
		padding: 0 26px 14px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.08);
		flex-shrink: 0;
	}
	.rea-tab {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 8px 16px;
		border-radius: 999px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--pomelli-on-surface-variant);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}
	.rea-tab.active {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		border-color: rgba(197, 209, 140, 0.35);
	}
	.rea-body {
		padding: 20px 26px 26px;
		overflow-y: auto;
		flex: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.loading-row {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.kpi-strip {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		gap: 10px;
	}
	.kpi-card {
		background: #1b1c1d;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 14px;
		padding: 12px 14px;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.kpi-card.accent {
		border-color: rgba(197, 209, 140, 0.28);
	}
	.kpi-card strong {
		font-size: 20px;
		color: var(--pomelli-primary);
		font-family: var(--font-display);
		font-style: italic;
	}
	.kpi-card span {
		font-size: 11.5px;
		color: var(--pomelli-muted);
	}
	.screen-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.scr-pill {
		padding: 6px 13px;
		border-radius: 999px;
		background: #1b1c1d;
		border: 1px solid rgba(255, 255, 255, 0.1);
		color: var(--pomelli-on-surface-variant);
		font-size: 12px;
		cursor: pointer;
	}
	.scr-pill.active {
		background: var(--pomelli-primary);
		color: #181c04;
		border-color: var(--pomelli-primary);
		font-weight: 600;
	}
	.compare-card {
		background: #1a1b1c;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 18px;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.compare-meta {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px;
	}
	.compare-meta > div {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.route-tag {
		font-family: var(--font-mono);
		font-size: 11.5px;
		color: var(--pomelli-muted);
	}
	.drag-hint {
		font-size: 12px;
		color: var(--pomelli-muted);
	}
	.compare-notes {
		margin: 0;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.slider-stage {
		position: relative;
		aspect-ratio: 16 / 10;
		width: 100%;
		border-radius: 14px;
		overflow: hidden;
		background: #111213;
		border: 1px solid rgba(255, 255, 255, 0.12);
		user-select: none;
	}
	.compare-img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top center;
		display: block;
		pointer-events: none;
	}
	.overlay-clip {
		position: absolute;
		inset: 0;
		pointer-events: none;
	}
	.divider-line {
		position: absolute;
		top: 0;
		bottom: 0;
		width: 2px;
		background: var(--pomelli-primary);
		transform: translateX(-1px);
		pointer-events: none;
		z-index: 3;
	}
	.divider-knob {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		width: 32px;
		height: 32px;
		border-radius: 50%;
		background: var(--pomelli-primary);
		color: #181c04;
		display: grid;
		place-items: center;
		box-shadow: 0 4px 16px rgba(0, 0, 0, 0.45);
	}
	.side-badge {
		position: absolute;
		top: 12px;
		padding: 4px 10px;
		border-radius: 999px;
		font-size: 11px;
		font-weight: 600;
		background: rgba(19, 19, 20, 0.78);
		color: #f3f3ee;
		border: 1px solid rgba(255, 255, 255, 0.16);
		z-index: 2;
		pointer-events: none;
		backdrop-filter: blur(6px);
	}
	.side-badge.left {
		left: 12px;
	}
	.side-badge.right {
		right: 12px;
		border-color: rgba(197, 209, 140, 0.45);
		color: var(--pomelli-primary);
	}
	.slider-input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		opacity: 0;
		cursor: ew-resize;
		z-index: 4;
		margin: 0;
	}
	.missing-shot {
		padding: 28px;
		text-align: center;
		color: var(--pomelli-muted);
		background: #141516;
		border-radius: 12px;
	}
	.tables-grid {
		display: grid;
		grid-template-columns: 1fr;
		gap: 14px;
	}
	.table-box {
		background: #1a1b1c;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 16px;
		padding: 16px;
		overflow-x: auto;
	}
	.table-box h3 {
		margin: 0 0 10px;
		font-size: 14.5px;
		color: #f3f3ee;
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 12px;
	}
	th,
	td {
		text-align: left;
		padding: 8px 10px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
		vertical-align: top;
	}
	th {
		color: var(--pomelli-muted);
		font-weight: 600;
		font-size: 11px;
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}
	code {
		font-family: var(--font-mono);
		font-size: 11px;
		color: #e4ebb8;
	}
	.ok-cell {
		color: #7ee3b1;
		font-weight: 600;
		white-space: nowrap;
	}
	.sub-cat {
		font-size: 10.5px;
		color: var(--pomelli-muted);
	}
	.detail-cell {
		color: var(--pomelli-on-surface-variant);
		line-height: 1.45;
	}
	.status-tag {
		display: inline-block;
		padding: 2px 8px;
		border-radius: 999px;
		font-size: 10.5px;
		font-weight: 600;
		white-space: nowrap;
	}
	.status-tag.ok {
		background: rgba(82, 196, 140, 0.16);
		color: #7ee3b1;
	}
	.status-tag.loc {
		background: rgba(230, 184, 92, 0.16);
		color: #f3cf7c;
	}
	.status-tag.ext {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
	}
	.ledger-pre {
		white-space: pre-wrap;
		font-family: var(--font-mono);
		font-size: 12px;
		line-height: 1.6;
		color: #dfe3db;
		margin: 0;
	}
</style>
