<script lang="ts">
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import type {
		CapabilityLane,
		CapabilityRoute,
		ProviderConfigView,
		ProviderProtocol,
		SystemOneBatchResult
	} from '$lib/shared/types';

	type ProviderFilter = 'all' | 'local' | 'cloud' | 'gateway' | 'system1' | 'media';

	let dialogEl = $state<HTMLDialogElement | null>(null);
	let saving = $state(false);
	let providerFilter = $state<ProviderFilter>('all');
	let testResults = $state<
		Record<string, { ok: boolean; latencyMs: number; sample?: string; error?: string; loading?: boolean }>
	>({});
	let fetchedModels = $state<Record<string, string[]>>({});
	let editDrafts = $state<
		Record<string, { baseUrl: string; apiKey: string; defaultModel: string; enabled: boolean }>
	>({});

	// Add Custom Gateway form
	let showAddCustom = $state(false);
	let customName = $state('');
	let customProtocol = $state<ProviderProtocol>('openai');
	let customBaseUrl = $state('http://127.0.0.1:4000/v1');
	let customModel = $state('');
	let customApiKey = $state('env://CUSTOM_GATEWAY_API_KEY');
	let customCaps = $state<CapabilityLane[]>(['chat', 'vision']);

	// System-1 Live Test Console
	let s1ProviderId = $state('ollama-systemone');
	let s1Model = $state('laya:322m-multilingual-bf16');
	let s1State = $state(
		'Artisan coffee brand with warm minimalist packaging launching a limited winter peppermint latte campaign on Instagram.'
	);
	let s1Running = $state(false);
	let s1Result = $state<SystemOneBatchResult | null>(null);

	let localRoutes = $state<CapabilityRoute[]>([]);

	$effect(() => {
		if (!dialogEl) return;
		const cleanup = attachDialogLightDismiss(dialogEl);
		if (appState.providerHubOpen && !dialogEl.open) {
			localRoutes = structuredClone($state.snapshot(appState.routes));
			const drafts: typeof editDrafts = {};
			for (const p of appState.providers) {
				drafts[p.id] = {
					baseUrl: p.baseUrl,
					apiKey: p.apiKeyMasked,
					defaultModel: p.defaultModel,
					enabled: p.enabled
				};
			}
			editDrafts = drafts;
			const s1r = appState.routes.find((r) => r.capability === 'system1');
			if (s1r) {
				s1ProviderId = s1r.providerId;
				s1Model = s1r.model;
			}
			dialogEl.showModal();
		} else if (!appState.providerHubOpen && dialogEl.open) {
			dialogEl.close();
		}
		return cleanup;
	});

	function handleClose() {
		appState.providerHubOpen = false;
	}

	function providersForLane(lane: CapabilityLane): ProviderConfigView[] {
		return appState.providers.filter((p) => p.capabilities.includes(lane));
	}

	function modelsForProvider(providerId: string): string[] {
		return appState.providers.find((p) => p.id === providerId)?.models ?? [];
	}

	function draftFor(p: ProviderConfigView) {
		return (
			editDrafts[p.id] ?? {
				baseUrl: p.baseUrl,
				apiKey: p.apiKeyMasked,
				defaultModel: p.defaultModel,
				enabled: p.enabled
			}
		);
	}

	function updateDraft(
		p: ProviderConfigView,
		patch: Partial<{ baseUrl: string; apiKey: string; defaultModel: string; enabled: boolean }>
	) {
		editDrafts[p.id] = { ...draftFor(p), ...patch };
	}

	function matchesFilter(p: ProviderConfigView, filter: ProviderFilter): boolean {
		switch (filter) {
			case 'all':
				return true;
			case 'local':
				return (
					p.id === 'ollama' ||
					p.id === 'ollama-systemone' ||
					p.id === 'wasm-studio' ||
					p.id === 'comfyui' ||
					p.baseUrl.startsWith('local://') ||
					p.baseUrl.includes('127.0.0.1') ||
					p.baseUrl.includes('localhost')
				);
			case 'cloud':
				return p.category === 'llm' && p.id !== 'ollama';
			case 'gateway':
				return p.category === 'gateway';
			case 'system1':
				return p.category === 'system1';
			case 'media':
				return (
					p.category === 'media' ||
					p.capabilities.includes('image') ||
					p.capabilities.includes('video')
				);
		}
	}

	const filterTabs = $derived<Array<{ id: ProviderFilter; label: string; count: number }>>([
		{ id: 'all', label: 'All', count: appState.providers.length },
		{
			id: 'local',
			label: 'Local & Free',
			count: appState.providers.filter((p) => matchesFilter(p, 'local')).length
		},
		{
			id: 'cloud',
			label: 'Cloud LLMs',
			count: appState.providers.filter((p) => matchesFilter(p, 'cloud')).length
		},
		{
			id: 'gateway',
			label: 'Gateways',
			count: appState.providers.filter((p) => matchesFilter(p, 'gateway')).length
		},
		{
			id: 'system1',
			label: 'System-1',
			count: appState.providers.filter((p) => matchesFilter(p, 'system1')).length
		},
		{
			id: 'media',
			label: 'Media',
			count: appState.providers.filter((p) => matchesFilter(p, 'media')).length
		}
	]);

	const filteredProviders = $derived(appState.providers.filter((p) => matchesFilter(p, providerFilter)));

	const routeSummary = $derived(
		appState.routes.map((r) => ({
			capability: r.capability,
			label: laneShortLabel[r.capability],
			icon: laneMeta[r.capability].icon,
			providerId: r.providerId,
			model: r.model
		}))
	);

	function toggleCustomCap(cap: CapabilityLane) {
		if (customCaps.includes(cap)) {
			if (customCaps.length > 1) customCaps = customCaps.filter((c) => c !== cap);
		} else {
			customCaps = [...customCaps, cap];
		}
	}

	async function saveRoutes() {
		saving = true;
		try {
			await pomelliGap.saveRoutes(localRoutes);
			await appState.refreshProviders();
			appState.toast('Saved capability routing');
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Failed to save routes');
		} finally {
			saving = false;
		}
	}

	async function applyOllamaTestPreset() {
		localRoutes = [
			{ capability: 'chat', providerId: 'ollama', model: 'gemma4:31b-cloud', temperature: 0.65, confidenceThreshold: 0.55 },
			{ capability: 'vision', providerId: 'ollama', model: 'gemma4:31b-cloud', temperature: 0.4, confidenceThreshold: 0.55 },
			{ capability: 'system1', providerId: 'ollama-systemone', model: 'laya:322m-multilingual-bf16', temperature: 1.0, confidenceThreshold: 0.55 },
			{ capability: 'image', providerId: 'wasm-studio', model: 'pomelli-wasm-v1', temperature: 0.7, confidenceThreshold: 0.55 },
			{ capability: 'video', providerId: 'wasm-studio', model: 'pomelli-wasm-v1', temperature: 0.7, confidenceThreshold: 0.55 }
		];
		await saveRoutes();
	}

	async function saveProvider(p: ProviderConfigView) {
		const d = editDrafts[p.id];
		if (!d) return;
		try {
			await pomelliGap.upsertProvider({
				id: p.id,
				name: p.name,
				category: p.category,
				protocol: p.protocol,
				baseUrl: d.baseUrl,
				apiKey: d.apiKey,
				defaultModel: d.defaultModel,
				models: p.models,
				capabilities: p.capabilities,
				extraHeaders: p.extraHeaders,
				enabled: d.enabled
			});
			await appState.refreshProviders();
			appState.toast(`Saved ${p.name}`);
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Failed to save provider');
		}
	}

	async function testProvider(p: ProviderConfigView) {
		testResults = { ...testResults, [p.id]: { ok: false, latencyMs: 0, loading: true } };
		try {
			const data = await pomelliGap.testProvider(p.id);
			testResults = { ...testResults, [p.id]: { ...data, loading: false } };
		} catch (err) {
			testResults = {
				...testResults,
				[p.id]: { ok: false, latencyMs: 0, error: err instanceof Error ? err.message : String(err), loading: false }
			};
		}
	}

	async function fetchModels(p: ProviderConfigView) {
		try {
			const data = await pomelliGap.listProviderModels(p.id);
			if (data.ok && Array.isArray(data.models)) {
				fetchedModels = { ...fetchedModels, [p.id]: data.models };
				await appState.refreshProviders();
				appState.toast(`Loaded ${data.models.length} models from ${p.name}`);
			} else {
				appState.toast(data.error || 'Could not fetch models');
			}
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Could not fetch models');
		}
	}

	async function addCustomProvider() {
		if (!customName.trim() || !customBaseUrl.trim()) return;
		try {
			const slug = customName
				.trim()
				.toLowerCase()
				.replace(/[^a-z0-9]+/g, '-')
				.replace(/^-+|-+$/g, '');
			await pomelliGap.upsertProvider({
				id: slug || `custom-${Date.now()}`,
				name: customName.trim(),
				category: 'gateway',
				protocol: customProtocol,
				baseUrl: customBaseUrl.trim(),
				apiKey: customApiKey.trim(),
				defaultModel: customModel.trim() || 'auto',
				models: customModel.trim() ? [customModel.trim()] : ['auto'],
				capabilities: customCaps,
				enabled: true
			});
			showAddCustom = false;
			customName = '';
			customModel = '';
			await appState.refreshProviders();
			providerFilter = 'gateway';
			appState.toast('Added custom gateway');
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Failed to add gateway');
		}
	}

	async function runSystem1Test() {
		s1Running = true;
		s1Result = null;
		try {
			s1Result = await pomelliGap.evaluateSystem1({
				state: s1State,
				questions: {
					best_channel: {
						type: 'choice',
						instructions: 'Which primary social channel fits best?',
						criteria: {
							instagram: 'Visual lifestyle, photography, aesthetic products',
							linkedin: 'B2B enterprise, software, corporate thought leadership',
							tiktok: 'Fast viral short video and Gen-Z trends'
						}
					},
					quality_score: {
						type: 'score',
						instructions: 'Rate brand coherence and campaign clarity',
						criteria: ['poor', 'fair', 'good', 'strong', 'exceptional']
					},
					brand_safe: {
						type: 'noul',
						instructions: 'Is this campaign suitable for public brand launch?'
					}
				}
			});
		} finally {
			s1Running = false;
		}
	}

	const laneShortLabel: Record<CapabilityLane, string> = {
		chat: 'Chat',
		vision: 'Vision',
		system1: 'System-1',
		image: 'Image',
		video: 'Video'
	};

	const laneMeta: Record<CapabilityLane, { title: string; desc: string; icon: string }> = {
		chat: {
			title: 'Chat & Strategy (System-2)',
			desc: 'Business DNA, Campaigns, Website HTML, Brand Book copy & Pomelli Agent',
			icon: 'auto_awesome'
		},
		vision: {
			title: 'Vision & Brand Inspection',
			desc: 'Visual style analysis & uploaded product photo understanding',
			icon: 'visibility'
		},
		system1: {
			title: 'System-1 Decision Engine',
			desc: 'Calibrated noul / choice / score routing (Laya, D3, Clef, Gemini Decision 1|2, Jev)',
			icon: 'bolt'
		},
		image: {
			title: 'Image / Photoshoot Studio',
			desc: 'Built-in Rust WASM Studio ($0) or Google Imagen / OpenAI / ComfyUI / Gateways',
			icon: 'photo_camera'
		},
		video: {
			title: 'Promo Video / Motion',
			desc: 'Built-in Canvas + WebM Studio ($0) or Google Veo / MiniMax / CogVideo',
			icon: 'movie'
		}
	};

	const allCapabilities: CapabilityLane[] = ['chat', 'vision', 'system1', 'image', 'video'];
</script>

<dialog
	bind:this={dialogEl}
	class="pomelli-dialog wide"
	closedby="any"
	aria-labelledby="hub-title"
	onclose={handleClose}
>
	<div class="hub-head">
		<div>
			<h2 id="hub-title" class="pomelli-heading" style="font-size:26px;">AI Providers, Gateways &amp; System-1</h2>
			<p class="hub-subtitle">
				Configure Ollama (local/:cloud), cloud LLMs, OpenAI-compatible gateways, media studios, and System-1 decision engines.
			</p>
		</div>
		<button type="button" class="btn-icon" aria-label="Close" onclick={handleClose}>
			<span class="material-symbols-outlined">close</span>
		</button>
	</div>

	<!-- Live Active-Routing Summary Strip -->
	<div class="routing-strip" aria-label="Active capability routing summary">
		{#each routeSummary as rs (rs.capability)}
			<button
				type="button"
				class="routing-chip"
				onclick={() => (appState.providerHubTab = 'routing')}
				title={`${rs.label}: ${rs.providerId} · ${rs.model}`}
			>
				<span class="material-symbols-outlined routing-chip-icon">{rs.icon}</span>
				<span class="routing-chip-lane">{rs.label}</span>
				<span class="routing-chip-val">{rs.model}</span>
			</button>
		{/each}
	</div>

	<div class="hub-tabs" role="tablist" aria-label="Provider Hub sections">
		<button
			type="button"
			role="tab"
			aria-selected={appState.providerHubTab === 'routing'}
			class={[appState.providerHubTab === 'routing' && 'active']}
			onclick={() => (appState.providerHubTab = 'routing')}
		>
			Capability Routing
		</button>
		<button
			type="button"
			role="tab"
			aria-selected={appState.providerHubTab === 'providers'}
			class={[appState.providerHubTab === 'providers' && 'active']}
			onclick={() => (appState.providerHubTab = 'providers')}
		>
			Providers &amp; Gateways ({appState.providers.length})
		</button>
		<button
			type="button"
			role="tab"
			aria-selected={appState.providerHubTab === 'system1'}
			class={[appState.providerHubTab === 'system1' && 'active']}
			onclick={() => (appState.providerHubTab = 'system1')}
		>
			System-1 Decision Console
		</button>
	</div>

	<div class="hub-body">
		{#if appState.providerHubTab === 'routing'}
			<div class="preset-bar">
				<div class="chip chip-lime">
					<span class="material-symbols-outlined" style="font-size:14px;">hub</span>
					Local preset: gemma4:31b-cloud + laya:322m-multilingual-bf16 + Rust WASM Studio
				</div>
				<button type="button" class="btn-pill btn-olive" onclick={applyOllamaTestPreset}>
					<span class="material-symbols-outlined" style="font-size:17px;">restart_alt</span>
					Apply Ollama Local Preset
				</button>
			</div>

			<div class="routes-grid">
				{#each localRoutes as route (route.capability)}
					<div class="route-card">
						<div class="route-head">
							<span class="material-symbols-outlined route-icon">{laneMeta[route.capability].icon}</span>
							<div>
								<div class="route-title">{laneMeta[route.capability].title}</div>
								<div class="route-desc">{laneMeta[route.capability].desc}</div>
							</div>
						</div>
						<div class="route-fields">
							<label class="hub-field">
								<span>Provider / Gateway</span>
								<select
									class="pomelli-select"
									bind:value={route.providerId}
									onchange={() => {
										const p = appState.providers.find((x) => x.id === route.providerId);
										if (p) route.model = p.defaultModel;
									}}
								>
									{#each providersForLane(route.capability) as c (c.id)}
										<option value={c.id}>{c.name}</option>
									{/each}
								</select>
							</label>
							<label class="hub-field">
								<span>Model</span>
								<input
									class="pomelli-input"
									list="models-{route.capability}"
									bind:value={route.model}
								/>
								<datalist id="models-{route.capability}">
									{#each modelsForProvider(route.providerId) as m (m)}
										<option value={m}></option>
									{/each}
								</datalist>
							</label>
							{#if route.capability === 'system1'}
								<label class="hub-field">
									<span>Escalate threshold ({route.confidenceThreshold})</span>
									<input
										type="range"
										min="0.1"
										max="0.95"
										step="0.05"
										bind:value={route.confidenceThreshold}
										class="hub-range"
									/>
								</label>
							{:else}
								<label class="hub-field">
									<span>Temperature ({route.temperature})</span>
									<input
										type="range"
										min="0"
										max="1.2"
										step="0.05"
										bind:value={route.temperature}
										class="hub-range"
									/>
								</label>
							{/if}
						</div>
					</div>
				{/each}
			</div>

			<div class="save-bar">
				<button type="button" class="btn-pill btn-primary" onclick={saveRoutes} disabled={saving}>
					<span class="material-symbols-outlined" style="font-size:18px;">save</span>
					Save Capability Routing
				</button>
			</div>
		{:else if appState.providerHubTab === 'providers'}
			<div class="filter-toolbar">
				<div class="filter-pills" role="tablist" aria-label="Filter providers by category">
					{#each filterTabs as ft (ft.id)}
						<button
							type="button"
							role="tab"
							aria-selected={providerFilter === ft.id}
							class={['filter-pill', providerFilter === ft.id && 'active']}
							onclick={() => (providerFilter = ft.id)}
						>
							<span>{ft.label}</span>
							<span class="filter-count">{ft.count}</span>
						</button>
					{/each}
				</div>
				<button type="button" class="btn-pill btn-olive" style="height:36px; font-size:12.5px;" onclick={() => (showAddCustom = !showAddCustom)}>
					<span class="material-symbols-outlined" style="font-size:16px;">add</span>
					Add Gateway
				</button>
			</div>

			<p class="env-hint">
				Supports literal keys or safe <code>env://VAR_NAME</code> references (never exposed in GET responses).
			</p>

			{#if showAddCustom}
				<div class="custom-box">
					<div class="provider-fields">
						<label class="hub-field">
							<span>Name</span>
							<input class="pomelli-input" placeholder="My vLLM / Proxy" bind:value={customName} />
						</label>
						<label class="hub-field">
							<span>Protocol</span>
							<select class="pomelli-select" bind:value={customProtocol}>
								<option value="openai">OpenAI-compatible (/v1/chat/completions)</option>
								<option value="anthropic">Anthropic (/v1/messages)</option>
								<option value="google">Google Gemini (/v1beta)</option>
								<option value="ollama">Ollama (/api/chat)</option>
								<option value="ollama-systemone">System-1 (/v1/systemone)</option>
								<option value="jev">Jev / OpenJev (/v1/systemone)</option>
								<option value="gemini-decision">Gemini Decision (:createDecisions)</option>
							</select>
						</label>
						<label class="hub-field">
							<span>Base URL</span>
							<input class="pomelli-input" bind:value={customBaseUrl} />
						</label>
						<label class="hub-field">
							<span>Default Model</span>
							<input class="pomelli-input" bind:value={customModel} placeholder="gpt-4.1" />
						</label>
						<label class="hub-field">
							<span>API Key / env://</span>
							<input class="pomelli-input" bind:value={customApiKey} />
						</label>
					</div>
					<div class="cap-toggle-row">
						<span class="cap-toggle-label">Capabilities:</span>
						{#each allCapabilities as cap (cap)}
							<button
								type="button"
								class={['cap-chip', customCaps.includes(cap) && 'active']}
								onclick={() => toggleCustomCap(cap)}
							>
								{cap}
							</button>
						{/each}
					</div>
					<div class="custom-actions">
						<button type="button" class="btn-pill btn-ghost" onclick={() => (showAddCustom = false)}>Cancel</button>
						<button type="button" class="btn-pill btn-primary" onclick={addCustomProvider}>Create Gateway</button>
					</div>
				</div>
			{/if}

			<div class="providers-list">
				{#if filteredProviders.length === 0}
					<div class="empty-filter">No providers match this category yet.</div>
				{/if}
				{#each filteredProviders as p (p.id)}
					<div class={['provider-card', !draftFor(p).enabled && 'provider-disabled']}>
						<div class="provider-top">
							<div>
								<div class="provider-title-row">
									<strong>{p.name}</strong>
									<span class="chip">{p.protocol}</span>
									{#each p.capabilities as cap (cap)}
										<span class="chip chip-lime cap-badge">{cap}</span>
									{/each}
								</div>
								<div class="provider-id">id: {p.id}</div>
							</div>
							<label class="gm3-switch">
								<input
									type="checkbox"
									role="switch"
									checked={draftFor(p).enabled}
									onchange={(e) =>
										updateDraft(p, { enabled: (e.currentTarget as HTMLInputElement).checked })}
								/>
								<span class="gm3-switch-track">
									<span class="gm3-switch-thumb"></span>
								</span>
								<span>{draftFor(p).enabled ? 'On' : 'Off'}</span>
							</label>
						</div>

						<div class="provider-fields">
							<label class="hub-field">
								<span>Base URL</span>
								<input
									class="pomelli-input"
									value={draftFor(p).baseUrl}
									oninput={(e) =>
										updateDraft(p, { baseUrl: (e.currentTarget as HTMLInputElement).value })}
								/>
							</label>
							<label class="hub-field">
								<span>Default Model</span>
								<input
									class="pomelli-input"
									list="pm-{p.id}"
									value={draftFor(p).defaultModel}
									oninput={(e) =>
										updateDraft(p, { defaultModel: (e.currentTarget as HTMLInputElement).value })}
								/>
								<datalist id="pm-{p.id}">
									{#each fetchedModels[p.id] ?? p.models as m (m)}
										<option value={m}></option>
									{/each}
								</datalist>
							</label>
							<label class="hub-field">
								<span>API Key (or env://VAR)</span>
								<input
									class="pomelli-input"
									value={draftFor(p).apiKey}
									placeholder="env://API_KEY or paste key"
									oninput={(e) =>
										updateDraft(p, { apiKey: (e.currentTarget as HTMLInputElement).value })}
								/>
							</label>
						</div>

						<div class="provider-actions-row">
							<div class="provider-btns">
								<button type="button" class="btn-pill btn-ghost sm-btn" onclick={() => saveProvider(p)}>Save</button>
								<button type="button" class="btn-pill btn-outline sm-btn" onclick={() => fetchModels(p)}>Fetch Models</button>
								<button type="button" class="btn-pill btn-olive sm-btn" onclick={() => testProvider(p)}>
									{#if testResults[p.id]?.loading}<span class="spinner"></span>{/if}
									Test Connection
								</button>
							</div>
							{#if testResults[p.id] && !testResults[p.id].loading}
								<span class={['chip', 'result-chip', testResults[p.id].ok ? 'chip-success' : 'chip-danger']}>
									{testResults[p.id].ok
										? `OK · ${testResults[p.id].latencyMs}ms · ${testResults[p.id].sample ?? ''}`
										: `Error: ${testResults[p.id].error?.slice(0, 80)}`}
								</span>
							{/if}
						</div>
					</div>
				{/each}
			</div>
		{:else}
			<div class="route-card" style="margin-bottom:16px;">
				<div class="provider-fields">
					<label class="hub-field">
						<span>System-1 Engine</span>
						<select
							class="pomelli-select"
							bind:value={s1ProviderId}
							onchange={() => {
								const p = appState.providers.find((x) => x.id === s1ProviderId);
								if (p) s1Model = p.defaultModel;
							}}
						>
							{#each providersForLane('system1') as sp (sp.id)}
								<option value={sp.id}>{sp.name}</option>
							{/each}
						</select>
					</label>
					<label class="hub-field">
						<span>Model</span>
						<input class="pomelli-input" bind:value={s1Model} list="s1-models" />
						<datalist id="s1-models">
							{#each appState.providers.find((p) => p.id === s1ProviderId)?.models ?? [] as m (m)}
								<option value={m}></option>
							{/each}
						</datalist>
					</label>
				</div>
				<label class="hub-field" style="margin-top:12px;">
					<span>State Context to Judge (batched <code>choice</code> + <code>score</code> + <code>noul</code> in 1 forward pass)</span>
					<textarea class="pomelli-textarea" rows="3" bind:value={s1State}></textarea>
				</label>
				<div class="save-bar" style="margin-top:12px;">
					<button type="button" class="btn-pill btn-primary" onclick={runSystem1Test} disabled={s1Running}>
						{#if s1Running}<span class="spinner"></span>{/if}
						<span class="material-symbols-outlined" style="font-size:17px;">bolt</span>
						Run Live System-1 Evaluation
					</button>
				</div>
			</div>

			{#if s1Result}
				<div class="route-card">
					<div class="s1-head">
						<div class="s1-badges">
							<span class="chip chip-lime">{s1Result.backend}</span>
							<span class="chip">{s1Result.model}</span>
							<span class="chip">{s1Result.latencyMs}ms</span>
						</div>
						<span class={['chip', s1Result.escalated ? 'chip-danger' : 'chip-success']}>
							{s1Result.escalated ? 'Escalated to System-2' : 'High-Confidence Verdict'}
						</span>
					</div>
					{#if s1Result.warning}
						<p class="s1-warning">{s1Result.warning}</p>
					{/if}
					<div class="verdict-grid">
						{#each Object.values(s1Result.verdicts) as v (v.id)}
							<div class="verdict-card">
								<div class="verdict-top">
									<span>{v.id}</span>
									<span class="chip" style="padding:1px 8px; font-size:10.5px;">{v.type}</span>
								</div>
								<div class="verdict-val">
									{v.type === 'noul' ? `${Math.round(Number(v.answer) * 100)}% YES` : v.answer}
								</div>
								<div class="verdict-conf">
									Confidence: {Math.round(v.confidence * 100)}%
									{#if v.escalated} · <span style="color:var(--pomelli-warning);">escalate ({v.reason})</span>{/if}
								</div>
								{#if v.probabilities}
									<div class="prob-list">
										{#each Object.entries(v.probabilities) as [k, prob] (k)}
											<div class="prob-row">
												<span class="prob-label">{v.legend?.[k] ?? k}</span>
												<div class="prob-track">
													<div class="prob-fill" style="width:{Math.round(prob * 100)}%;"></div>
												</div>
												<span class="prob-pct">{Math.round(prob * 100)}%</span>
											</div>
										{/each}
									</div>
								{/if}
							</div>
						{/each}
					</div>
				</div>
			{/if}
		{/if}
	</div>
</dialog>

<style>
	.hub-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		padding: 22px 28px 12px;
		gap: 16px;
		flex-shrink: 0;
	}
	.hub-subtitle {
		margin: 4px 0 0;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.routing-strip {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		padding: 0 28px 14px;
		flex-shrink: 0;
	}
	.routing-chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 4px 10px;
		border-radius: 999px;
		background: #171819;
		border: 1px solid var(--pomelli-border-subtle);
		color: var(--pomelli-on-surface-variant);
		font-size: 11.5px;
		cursor: pointer;
		max-width: 250px;
		white-space: nowrap;
		transition: border-color 0.14s ease, color 0.14s ease;
	}
	.routing-chip:hover {
		border-color: rgba(197, 209, 140, 0.35);
		color: #f3f3ee;
	}
	.routing-chip-icon {
		font-size: 13px;
		color: var(--pomelli-primary);
		flex-shrink: 0;
	}
	.routing-chip-lane {
		color: var(--pomelli-muted);
		font-weight: 500;
		white-space: nowrap;
		flex-shrink: 0;
	}
	.routing-chip-val {
		color: var(--pomelli-on-surface);
		font-weight: 500;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.hub-tabs {
		display: flex;
		gap: 6px;
		padding: 2px 28px 14px;
		border-bottom: 1px solid var(--pomelli-border-subtle);
		overflow-x: auto;
		flex-shrink: 0;
	}
	.hub-tabs button {
		padding: 8px 16px;
		border-radius: 999px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--pomelli-on-surface-variant);
		font-weight: 500;
		font-size: 13px;
		cursor: pointer;
		white-space: nowrap;
		flex-shrink: 0;
		transition: background-color 0.14s ease, color 0.14s ease;
	}
	.hub-tabs button:hover {
		background: rgba(255, 255, 255, 0.05);
		color: #f3f3ee;
	}
	.hub-tabs button.active {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		border-color: rgba(197, 209, 140, 0.32);
	}
	.hub-body {
		padding: 20px 28px 26px;
		overflow-y: auto;
		flex: 1;
		min-height: 0;
	}
	.preset-bar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 12px;
		margin-bottom: 16px;
	}
	.routes-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(360px, 1fr));
		gap: 14px;
	}
	.route-card,
	.provider-card,
	.custom-box {
		background: #1a1b1c;
		border: 1px solid var(--pomelli-border-subtle);
		border-radius: 16px;
		padding: 16px;
		transition: border-color 0.14s ease, opacity 0.14s ease;
	}
	.provider-disabled {
		opacity: 0.72;
	}
	.route-head {
		display: flex;
		align-items: center;
		gap: 10px;
		margin-bottom: 8px;
	}
	.route-icon {
		color: var(--pomelli-primary);
	}
	.route-title {
		font-weight: 600;
		font-size: 14px;
	}
	.route-desc {
		font-size: 12px;
		color: var(--pomelli-muted);
	}
	.custom-box {
		margin-bottom: 14px;
		border-color: rgba(197, 209, 140, 0.32);
	}
	.cap-toggle-row {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 6px;
		margin-top: 12px;
	}
	.cap-toggle-label {
		font-size: 12px;
		color: var(--pomelli-muted);
		margin-right: 4px;
	}
	.cap-chip {
		padding: 4px 10px;
		border-radius: 999px;
		border: 1px solid var(--pomelli-border-subtle);
		background: transparent;
		color: var(--pomelli-on-surface-variant);
		font-size: 11.5px;
		cursor: pointer;
	}
	.cap-chip.active {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		border-color: rgba(197, 209, 140, 0.35);
	}
	.custom-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		margin-top: 12px;
	}
	.route-fields,
	.provider-fields {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 10px;
		margin-top: 10px;
	}
	.hub-field {
		display: flex;
		flex-direction: column;
		gap: 5px;
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
	}
	.hub-range {
		accent-color: var(--pomelli-primary);
		width: 100%;
		margin-top: 8px;
	}
	.save-bar {
		display: flex;
		justify-content: flex-end;
		margin-top: 18px;
	}
	.filter-toolbar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
		margin-bottom: 10px;
	}
	.filter-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.filter-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 12px;
		border-radius: 999px;
		border: 1px solid var(--pomelli-border-subtle);
		background: rgba(255, 255, 255, 0.03);
		color: var(--pomelli-on-surface-variant);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.14s ease, border-color 0.14s ease, color 0.14s ease;
	}
	.filter-pill:hover {
		background: rgba(255, 255, 255, 0.07);
		color: #f3f3ee;
	}
	.filter-pill.active {
		background: var(--pomelli-primary);
		color: #181c04;
		border-color: var(--pomelli-primary);
	}
	.filter-count {
		font-size: 11px;
		opacity: 0.72;
		font-variant-numeric: tabular-nums;
	}
	.env-hint {
		margin: 0 0 14px;
		font-size: 12.5px;
		color: var(--pomelli-muted);
	}
	.providers-list {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.empty-filter {
		padding: 32px;
		text-align: center;
		color: var(--pomelli-muted);
		border: 1px dashed var(--pomelli-border-subtle);
		border-radius: 14px;
	}
	.provider-top {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 12px;
	}
	.provider-title-row {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.cap-badge {
		font-size: 10.5px;
		padding: 2px 8px;
	}
	.provider-id {
		font-size: 11.5px;
		color: var(--pomelli-muted);
		margin-top: 2px;
		font-family: var(--font-mono);
	}
	.provider-actions-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		flex-wrap: wrap;
		margin-top: 12px;
	}
	.provider-btns {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	.sm-btn {
		height: 34px;
		font-size: 12.5px;
		padding: 0 16px;
	}
	.result-chip {
		font-size: 11.5px;
	}
	.s1-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px;
		margin-bottom: 14px;
	}
	.s1-badges {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.s1-warning {
		color: var(--pomelli-warning);
		font-size: 12.5px;
		margin: 0 0 10px;
	}
	.verdict-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
		gap: 12px;
	}
	.verdict-card {
		background: var(--pomelli-surface-card);
		border: 1px solid var(--pomelli-border-subtle);
		border-radius: 12px;
		padding: 14px;
	}
	.verdict-top {
		display: flex;
		justify-content: space-between;
		font-size: 12px;
		color: var(--pomelli-muted);
	}
	.verdict-val {
		font-size: 20px;
		font-weight: 700;
		margin: 6px 0;
		color: var(--pomelli-primary);
	}
	.verdict-conf {
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
	}
	.prob-list {
		margin-top: 8px;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	.prob-row {
		display: grid;
		grid-template-columns: 86px 1fr 40px;
		align-items: center;
		gap: 6px;
		font-size: 11px;
	}
	.prob-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.prob-track {
		height: 6px;
		background: rgba(255, 255, 255, 0.08);
		border-radius: 99px;
		overflow: hidden;
	}
	.prob-fill {
		height: 100%;
		background: var(--pomelli-primary);
	}
	.prob-pct {
		text-align: right;
		font-variant-numeric: tabular-nums;
	}
</style>
