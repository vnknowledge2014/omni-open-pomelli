import type {
	BusinessProfile,
	CapabilityRoute,
	ProviderConfigView
} from '$lib/shared/types';
import {
	onGapReceipt,
	pomelliGap,
	type GapReceiptSummary,
	type GapRuntimeStatus
} from '$lib/gap/pomelli-client';

class AppState {
	businesses = $state<BusinessProfile[]>([]);
	activeBusiness = $state<BusinessProfile | null>(null);
	providers = $state<ProviderConfigView[]>([]);
	routes = $state<CapabilityRoute[]>([]);
	gapStatus = $state<GapRuntimeStatus | null>(null);
	recentReceipts = $state<GapReceiptSummary[]>([]);
	hydrated = $state(false);
	agentOpen = $state(false);
	providerHubOpen = $state(false);
	providerHubTab = $state<'routing' | 'providers' | 'system1'>('routing');
	reaModalOpen = $state(false);
	switchBusinessOpen = $state(false);
	bannerDismissed = $state(false);
	toastMessage = $state<string | null>(null);
	private toastTimer: ReturnType<typeof setTimeout> | null = null;
	private booting = false;

	constructor() {
		onGapReceipt((receipt) => {
			this.recentReceipts = [receipt, ...this.recentReceipts].slice(0, 24);
		});
	}

	async bootstrap() {
		if (this.hydrated || this.booting) return;
		this.booting = true;
		try {
			const data = await pomelliGap.bootstrap();
			this.businesses = data.businesses;
			this.activeBusiness = data.activeBusiness;
			this.providers = data.providers;
			this.routes = data.routes;
			this.bannerDismissed = data.bannerDismissed;
			this.gapStatus = data.gapStatus;
			this.hydrated = true;
		} catch (err) {
			console.error('GAP bootstrap failed:', err);
		} finally {
			this.booting = false;
		}
	}

	hydrate(data: {
		businesses: BusinessProfile[];
		activeBusiness: BusinessProfile | null;
		providers: ProviderConfigView[];
		routes: CapabilityRoute[];
		bannerDismissed?: boolean;
	}) {
		this.businesses = data.businesses;
		this.activeBusiness = data.activeBusiness;
		this.providers = data.providers;
		this.routes = data.routes;
		if (typeof data.bannerDismissed === 'boolean') {
			this.bannerDismissed = data.bannerDismissed;
		}
	}

	toast(msg: string) {
		this.toastMessage = msg;
		if (this.toastTimer) clearTimeout(this.toastTimer);
		this.toastTimer = setTimeout(() => {
			this.toastMessage = null;
		}, 3600);
	}

	get activeChatLabel(): string {
		const route = this.routes.find((r) => r.capability === 'chat');
		if (!route) return 'ollama · gemma4:31b-cloud';
		return `${route.providerId} · ${route.model}`;
	}

	get activeSystem1Label(): string {
		const route = this.routes.find((r) => r.capability === 'system1');
		if (!route) return 'laya:322m-multilingual-bf16';
		return route.model;
	}

	async refreshProviders() {
		try {
			const data = await pomelliGap.listProviders();
			this.providers = data.providers;
			this.routes = data.routes;
		} catch (err) {
			console.error('refreshProviders failed:', err);
		}
	}

	async refreshBusinesses() {
		try {
			const data = await pomelliGap.listBusinesses();
			this.businesses = data.businesses;
			this.activeBusiness = data.active;
		} catch (err) {
			console.error('refreshBusinesses failed:', err);
		}
	}

	async refreshGapStatus() {
		try {
			this.gapStatus = await pomelliGap.gapStatus();
		} catch {
			// ignore
		}
	}
}

export const appState = new AppState();

/**
 * Light-dismiss fallback for browsers without native <dialog closedby="any">
 * (per Modern Web Guidance).
 */
export function attachDialogLightDismiss(dialog: HTMLDialogElement | null) {
	if (!dialog || typeof HTMLDialogElement === 'undefined') return () => {};
	if ('closedBy' in HTMLDialogElement.prototype) return () => {};
	const isOutside = (e: PointerEvent) => {
		const r = dialog.getBoundingClientRect();
		return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
	};
	let pressedOutside = false;
	const onDown = (e: PointerEvent) => {
		pressedOutside = isOutside(e);
	};
	const onUp = (e: PointerEvent) => {
		if (pressedOutside && isOutside(e)) dialog.close();
	};
	dialog.addEventListener('pointerdown', onDown);
	dialog.addEventListener('pointerup', onUp);
	return () => {
		dialog.removeEventListener('pointerdown', onDown);
		dialog.removeEventListener('pointerup', onUp);
	};
}
