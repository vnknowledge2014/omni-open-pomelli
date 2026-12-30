<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { appState } from '$lib/client/state.svelte';
	import { startDictation, type DictationHandle } from '$lib/client/speech';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { i18n, t } from '$lib/i18n/index.svelte';
	import type { AgentMessageRecord } from '$lib/shared/types';

	let {
		businessId,
		onClose
	}: {
		businessId: string;
		onClose?: () => void;
	} = $props();

	let messages = $state<AgentMessageRecord[]>([]);
	let input = $state('');
	let sending = $state(false);
	let streamStage = $state('');
	let listening = $state(false);
	let dictationHandle: DictationHandle | null = null;
	let scrollEl = $state<HTMLDivElement | null>(null);

	function handleComposerAction() {
		if (input.trim()) {
			send();
			return;
		}
		if (listening) {
			dictationHandle?.stop();
			listening = false;
			return;
		}
		listening = true;
		dictationHandle = startDictation({
			lang: i18n.speechLang,
			onResult: (transcript, isFinal) => {
				if (isFinal) input = input ? `${input} ${transcript}` : transcript;
			},
			onStatus: (msg) => appState.toast(msg, 'info'),
			onEnd: () => (listening = false),
			onError: (msg) => {
				listening = false;
				appState.toast(msg, 'error');
			},
			onUnsupported: () => {
				listening = false;
				appState.toast('Voice dictation is not supported in this browser', 'warning');
			}
		});
	}

	function scrollToBottom() {
		queueMicrotask(() => {
			if (scrollEl) scrollEl.scrollTop = scrollEl.scrollHeight;
		});
	}

	async function loadMessages() {
		if (!businessId) return;
		try {
			messages = await pomelliGap.listAgentMessages(businessId);
			scrollToBottom();
		} catch (err) {
			console.error('listAgentMessages failed:', err);
		}
	}

	$effect(() => {
		if (businessId) loadMessages();
	});

	async function send() {
		const text = input.trim();
		if (!text || sending) return;
		sending = true;
		streamStage = t('agent.connectAgui');
		input = '';
		const tempId = `tmp_${Date.now()}`;
		messages = [
			...messages,
			{
				id: tempId,
				businessId,
				role: 'user',
				content: text,
				attachments: [],
				system1Route: null,
				toolActions: [],
				createdAt: new Date().toISOString()
			}
		];
		scrollToBottom();
		try {
			const pageCtx = `${page.url.pathname} [lang=${i18n.locale}]`;
			const streamed = await pomelliGap
				.streamAgUiAgent(businessId, text, pageCtx, (evt) => {
					if (evt.type === 'RUN_STARTED') streamStage = 'AG-UI Run started · Cedar verified…';
					else if (evt.type === 'TOOL_CALL_START') streamStage = 'Executing GAP-QL mutation…';
					else if (evt.type === 'TOOL_CALL_RESULT') streamStage = 'System-1 routed · composing reply…';
					else if (evt.type === 'RUN_FINISHED') streamStage = '';
				})
				.catch(() => null);
			const data =
				streamed ?? (await pomelliGap.sendAgentMessage(businessId, text, pageCtx));
			if (data?.userMessage && data?.assistantMessage) {
				messages = [
					...messages.filter((m) => m.id !== tempId),
					data.userMessage,
					data.assistantMessage
				];
				scrollToBottom();
			} else {
				await loadMessages();
			}
		} catch {
			appState.toast('Could not reach Pomelli Agent');
		} finally {
			sending = false;
			streamStage = '';
		}
	}

	function onKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && !e.shiftKey) {
			e.preventDefault();
			send();
		}
	}
</script>

<aside class="agent-panel" aria-label={t('agent.title')}>
	<div class="agent-header">
		<div class="agent-title-row">
			<span class="material-symbols-outlined" style="font-size:18px; color:#f3f3ee;">rocket_launch</span>
			<span class="agent-title">{t('agent.title')}</span>
		</div>
		{#if onClose}
			<button type="button" class="btn-icon agent-close" aria-label="Close chat" onclick={onClose}>
				<span class="material-symbols-outlined" style="font-size:18px;">close</span>
			</button>
		{/if}
	</div>

	<div class="agent-stream" bind:this={scrollEl}>
		{#if messages.length === 0}
			<div class="msg-assistant">
				<p>
					Hi 👋 I'm an agent in Pomelli, your go-to AI here to team up on building
					<strong>{appState.activeBusiness?.name || 'your brand'}</strong>.
				</p>
				<p>{t('agent.greeting')}</p>
				<div class="agent-actions">
					<button type="button" class="action-pill" onclick={() => goto('/photoshoot')}>
						<span class="material-symbols-outlined" style="font-size:15px;">open_in_new</span>
						Create Photoshoot
					</button>
					<button type="button" class="action-pill" onclick={() => goto('/campaigns')}>
						<span class="material-symbols-outlined" style="font-size:15px;">open_in_new</span>
						Create Campaigns
					</button>
					<button type="button" class="action-pill" onclick={() => goto('/brand-book')}>
						<span class="material-symbols-outlined" style="font-size:15px;">open_in_new</span>
						Create Brand Book
					</button>
				</div>
			</div>
		{:else}
			{#each messages as m (m.id)}
				{#if m.role === 'user'}
					<div class="msg-user">{m.content}</div>
				{:else}
					<div class="msg-assistant">
						{#if m.system1Route?.verdicts?.intent}
							<div class="s1-mini">
								<span class="material-symbols-outlined" style="font-size:13px;">bolt</span>
								System-1: {m.system1Route.verdicts.intent.answer}
								({Math.round((m.system1Route.verdicts.intent.confidence || 0) * 100)}%)
							</div>
						{/if}
						<div class="msg-text">{m.content}</div>
						{#if m.toolActions.length}
							<div class="agent-actions">
								{#each m.toolActions as act (`${m.id}-${act.route}-${act.label}`)}
									<button type="button" class="action-pill" onclick={() => goto(act.route)}>
										<span class="material-symbols-outlined" style="font-size:15px;">open_in_new</span>
										{act.label}
									</button>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
			{/each}
		{/if}
		{#if sending}
			<div class="msg-thinking">
				<span class="spinner"></span>
				<span>{streamStage || t('agent.thinking')}</span>
			</div>
		{/if}
	</div>

	<div class="agent-composer-wrap">
		<div class="agent-composer">
			<button
				type="button"
				class="btn-icon composer-icon"
				aria-label="Add files"
				onclick={() => goto('/bdna/assets')}
			>
				<span class="material-symbols-outlined" style="font-size:18px;">add</span>
			</button>
			<input
				type="text"
				placeholder={t('agent.placeholder')}
				aria-label={t('agent.placeholder')}
				bind:value={input}
				onkeydown={onKeydown}
				disabled={sending}
			/>
			<button
				type="button"
				class={['btn-icon', 'composer-icon', (input.trim() || listening) && 'composer-send-ready']}
				aria-label={input.trim() ? 'Send message' : listening ? 'Stop voice input' : 'Voice input'}
				onclick={handleComposerAction}
				disabled={sending}
			>
				<span class="material-symbols-outlined" style="font-size:18px;">
					{input.trim() ? 'send' : listening ? 'graphic_eq' : 'mic'}
				</span>
			</button>
		</div>
	</div>
</aside>

<style>
	.agent-panel {
		background: var(--pomelli-agent-bg);
		border: 1px solid var(--pomelli-border-subtle);
		border-radius: 22px;
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 500px;
		overflow: hidden;
		box-shadow: 0 18px 50px rgba(0, 0, 0, 0.36);
	}
	.agent-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 14px 14px 12px 18px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
	}
	.agent-title-row {
		display: flex;
		align-items: center;
		gap: 9px;
	}
	.agent-title {
		font-weight: 600;
		font-size: 14.5px;
		color: #f3f3ee;
	}
	.agent-close {
		width: 30px;
		height: 30px;
	}
	.agent-stream {
		flex: 1;
		overflow-y: auto;
		padding: 16px 18px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.msg-assistant {
		font-size: 13.5px;
		color: #e6e8e4;
		line-height: 1.55;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.msg-assistant p {
		margin: 0;
	}
	.msg-text {
		white-space: pre-wrap;
	}
	.msg-thinking {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.msg-user {
		align-self: flex-end;
		max-width: 86%;
		padding: 9px 14px;
		border-radius: 16px 16px 4px 16px;
		background: rgba(197, 209, 140, 0.14);
		border: 1px solid rgba(197, 209, 140, 0.28);
		font-size: 13.5px;
		color: #f3f5ea;
	}
	.s1-mini {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		align-self: flex-start;
		padding: 2px 9px;
		border-radius: 999px;
		font-size: 11px;
		background: rgba(82, 196, 140, 0.14);
		color: #7ee3b1;
	}
	.agent-actions {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		margin-top: 4px;
	}
	.action-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 7px 14px;
		border-radius: 999px;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.26);
		color: #f3f3ee;
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.15s ease, border-color 0.15s ease;
	}
	.action-pill:hover {
		background: rgba(197, 209, 140, 0.14);
		border-color: var(--pomelli-primary);
	}
	.agent-composer-wrap {
		padding: 12px 14px 14px;
	}
	.agent-composer {
		display: flex;
		align-items: center;
		gap: 6px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.14);
		border-radius: 999px;
		padding: 4px 6px;
		transition: border-color 0.15s ease, box-shadow 0.15s ease;
	}
	.agent-composer:focus-within {
		border-color: rgba(197, 209, 140, 0.45);
		box-shadow: 0 0 0 2px rgba(197, 209, 140, 0.12);
	}
	.agent-composer input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		font-size: 13.5px;
		color: #f3f3ee;
		min-width: 0;
	}
	.composer-icon {
		width: 30px;
		height: 30px;
	}
	.composer-send-ready {
		color: var(--pomelli-primary);
	}
</style>
