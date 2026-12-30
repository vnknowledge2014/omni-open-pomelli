import { pomelliGap } from '$lib/gap/pomelli-client';

export interface DictationHandle {
	stop: () => void;
}

interface SpeechRecognitionResultItem {
	transcript: string;
}

interface SpeechRecognitionEventLike {
	resultIndex: number;
	results: ArrayLike<{
		isFinal: boolean;
		0: SpeechRecognitionResultItem;
	}>;
}

interface SpeechRecognitionLike {
	lang: string;
	continuous: boolean;
	interimResults: boolean;
	onresult: ((ev: SpeechRecognitionEventLike) => void) | null;
	onerror: ((ev: { error?: string }) => void) | null;
	onend: (() => void) | null;
	start: () => void;
	stop: () => void;
}

type SpeechRecognitionCtor = new () => SpeechRecognitionLike;

const MAX_LOCAL_RECORD_MS = 45_000;

// Remember when browser-cloud Web Speech API is blocked (e.g. Omni Browser / Chromium without Google Speech key)
// so subsequent mic clicks jump straight to local GAP Whisper STT without flashing an error.
let webSpeechNetworkBlocked = false;

export function isDictationSupported(): boolean {
	if (typeof window === 'undefined') return false;
	const w = window as unknown as {
		SpeechRecognition?: SpeechRecognitionCtor;
		webkitSpeechRecognition?: SpeechRecognitionCtor;
		MediaRecorder?: typeof MediaRecorder;
	};
	const canRecord =
		Boolean(w.MediaRecorder) && typeof navigator !== 'undefined' && Boolean(navigator.mediaDevices?.getUserMedia);
	return Boolean(w.SpeechRecognition || w.webkitSpeechRecognition || canRecord);
}

function canUseLocalRecorder(): boolean {
	return (
		typeof window !== 'undefined' &&
		typeof MediaRecorder !== 'undefined' &&
		typeof navigator !== 'undefined' &&
		Boolean(navigator.mediaDevices?.getUserMedia)
	);
}

function pickRecorderMimeType(): string {
	if (typeof MediaRecorder === 'undefined' || typeof MediaRecorder.isTypeSupported !== 'function') {
		return 'audio/webm';
	}
	for (const candidate of ['audio/webm;codecs=opus', 'audio/webm', 'audio/mp4', 'audio/ogg;codecs=opus']) {
		if (MediaRecorder.isTypeSupported(candidate)) return candidate;
	}
	return 'audio/webm';
}

function blobToBase64(blob: Blob): Promise<string> {
	return new Promise((resolve, reject) => {
		const reader = new FileReader();
		reader.onload = () => {
			const res = typeof reader.result === 'string' ? reader.result : '';
			const idx = res.indexOf(';base64,');
			resolve(idx >= 0 ? res.slice(idx + 8) : res);
		};
		reader.onerror = () => reject(new Error('Failed to encode recorded audio'));
		reader.readAsDataURL(blob);
	});
}

/**
 * Starts voice dictation via Web Speech API when available, and seamlessly falls back to
 * local MediaRecorder -> GAP `Query.transcribeAudio` (local Whisper STT) when Web Speech
 * fails with `network` or `service-not-allowed` (e.g. Omni Browser / offline Chromium).
 */
export function startDictation(opts: {
	lang?: string;
	onResult: (transcript: string, isFinal: boolean) => void;
	onStatus?: (message: string) => void;
	onEnd?: () => void;
	onError?: (message: string) => void;
	onUnsupported?: () => void;
}): DictationHandle {
	if (typeof window === 'undefined') {
		opts.onUnsupported?.();
		return { stop: () => {} };
	}

	let stopped = false;
	let activeStop = () => {};

	const startLocalRecorder = () => {
		if (!canUseLocalRecorder()) {
			opts.onError?.('Voice input unavailable: browser speech network blocked and microphone recorder missing');
			opts.onEnd?.();
			return;
		}
		const mimeType = pickRecorderMimeType();
		let stream: MediaStream | null = null;
		let recorder: MediaRecorder | null = null;
		let maxTimer: ReturnType<typeof setTimeout> | null = null;
		let finalized = false;

		const cleanupStream = () => {
			if (maxTimer) {
				clearTimeout(maxTimer);
				maxTimer = null;
			}
			if (stream) {
				for (const track of stream.getTracks()) track.stop();
				stream = null;
			}
		};

		activeStop = () => {
			if (finalized) return;
			finalized = true;
			stopped = true;
			if (recorder && recorder.state !== 'inactive') {
				try {
					recorder.stop();
					return;
				} catch {
					// fall through to cleanup
				}
			}
			cleanupStream();
			opts.onEnd?.();
		};

		void navigator.mediaDevices
			.getUserMedia({ audio: true })
			.then((media) => {
				if (stopped) {
					for (const track of media.getTracks()) track.stop();
					return;
				}
				stream = media;
				const chunks: BlobPart[] = [];
				try {
					recorder = new MediaRecorder(media, { mimeType });
				} catch {
					recorder = new MediaRecorder(media);
				}
				const actualMime = recorder.mimeType || mimeType;

				recorder.ondataavailable = (ev) => {
					if (ev.data && ev.data.size > 0) chunks.push(ev.data);
				};

				recorder.onerror = () => {
					cleanupStream();
					opts.onError?.('Microphone recording failed');
					opts.onEnd?.();
				};

				recorder.onstop = () => {
					cleanupStream();
					const blob = new Blob(chunks, { type: actualMime });
					if (blob.size < 256) {
						opts.onEnd?.();
						return;
					}
					opts.onStatus?.('Transcribing locally via Whisper…');
					void blobToBase64(blob)
						.then((b64) => pomelliGap.transcribeAudio(b64, actualMime, opts.lang))
						.then((res) => {
							if (res.ok && res.text.trim()) {
								opts.onResult(res.text.trim(), true);
							} else if (!res.ok) {
								opts.onError?.(res.error || 'Local Whisper transcription failed');
							} else {
								opts.onStatus?.('No speech detected in recording');
							}
						})
						.catch((err) => {
							opts.onError?.(err instanceof Error ? err.message : 'Local Whisper request failed');
						})
						.finally(() => {
							opts.onEnd?.();
						});
				};

				recorder.start(250);
				opts.onStatus?.('Recording locally (GAP Whisper) — click mic to stop');
				maxTimer = setTimeout(() => activeStop(), MAX_LOCAL_RECORD_MS);
			})
			.catch((err) => {
				cleanupStream();
				const msg = err instanceof Error ? err.message : 'Microphone access denied';
				opts.onError?.(`Voice input error: ${msg}`);
				opts.onEnd?.();
			});
	};

	const w = window as unknown as {
		SpeechRecognition?: SpeechRecognitionCtor;
		webkitSpeechRecognition?: SpeechRecognitionCtor;
	};
	const Ctor = w.SpeechRecognition || w.webkitSpeechRecognition;

	if (!Ctor && !canUseLocalRecorder()) {
		opts.onUnsupported?.();
		return { stop: () => {} };
	}

	if (!Ctor || webSpeechNetworkBlocked) {
		startLocalRecorder();
		return { stop: () => activeStop() };
	}

	const recognition = new Ctor();
	recognition.lang = opts.lang || (navigator.language || 'en-US');
	recognition.continuous = false;
	recognition.interimResults = true;
	let fallingBack = false;

	activeStop = () => {
		if (!stopped && !fallingBack) {
			stopped = true;
			try {
				recognition.stop();
			} catch {
				// ignore stop errors when already inactive
			}
		}
	};

	recognition.onresult = (event) => {
		let interim = '';
		let finalText = '';
		for (let i = event.resultIndex; i < event.results.length; i++) {
			const res = event.results[i];
			const text = res?.[0]?.transcript ?? '';
			if (res.isFinal) finalText += text;
			else interim += text;
		}
		if (finalText.trim()) opts.onResult(finalText.trim(), true);
		else if (interim.trim()) opts.onResult(interim.trim(), false);
	};

	recognition.onerror = (event) => {
		if (stopped || !event.error || event.error === 'no-speech' || event.error === 'aborted') {
			return;
		}
		if ((event.error === 'network' || event.error === 'service-not-allowed') && canUseLocalRecorder()) {
			webSpeechNetworkBlocked = true;
			fallingBack = true;
			try {
				recognition.stop();
			} catch {
				// ignore
			}
			startLocalRecorder();
			return;
		}
		opts.onError?.(`Voice input error: ${event.error}`);
	};

	recognition.onend = () => {
		if (fallingBack) return;
		stopped = true;
		opts.onEnd?.();
	};

	try {
		recognition.start();
	} catch (err) {
		if (canUseLocalRecorder()) {
			fallingBack = true;
			startLocalRecorder();
		} else {
			opts.onError?.(err instanceof Error ? err.message : 'Unable to start voice dictation');
			opts.onEnd?.();
		}
	}

	return {
		stop: () => activeStop()
	};
}
