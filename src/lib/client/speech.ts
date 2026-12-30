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

export function isDictationSupported(): boolean {
	if (typeof window === 'undefined') return false;
	const w = window as unknown as {
		SpeechRecognition?: SpeechRecognitionCtor;
		webkitSpeechRecognition?: SpeechRecognitionCtor;
	};
	return Boolean(w.SpeechRecognition || w.webkitSpeechRecognition);
}

/**
 * Starts browser-native voice dictation via Web Speech API (zero server cost).
 * Gracefully invokes onUnsupported when the current browser lacks SpeechRecognition.
 */
export function startDictation(opts: {
	lang?: string;
	onResult: (transcript: string, isFinal: boolean) => void;
	onEnd?: () => void;
	onError?: (message: string) => void;
	onUnsupported?: () => void;
}): DictationHandle {
	if (typeof window === 'undefined') {
		opts.onUnsupported?.();
		return { stop: () => {} };
	}

	const w = window as unknown as {
		SpeechRecognition?: SpeechRecognitionCtor;
		webkitSpeechRecognition?: SpeechRecognitionCtor;
	};
	const Ctor = w.SpeechRecognition || w.webkitSpeechRecognition;
	if (!Ctor) {
		opts.onUnsupported?.();
		return { stop: () => {} };
	}

	const recognition = new Ctor();
	recognition.lang = opts.lang || (navigator.language || 'en-US');
	recognition.continuous = false;
	recognition.interimResults = true;

	let stopped = false;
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
		if (!stopped && event.error && event.error !== 'no-speech' && event.error !== 'aborted') {
			opts.onError?.(`Voice input error: ${event.error}`);
		}
	};

	recognition.onend = () => {
		stopped = true;
		opts.onEnd?.();
	};

	try {
		recognition.start();
	} catch (err) {
		opts.onError?.(err instanceof Error ? err.message : 'Unable to start voice dictation');
		opts.onEnd?.();
	}

	return {
		stop: () => {
			if (!stopped) {
				stopped = true;
				try {
					recognition.stop();
				} catch {
					// ignore stop errors when already inactive
				}
			}
		}
	};
}
