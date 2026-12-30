import { pomelliGap } from '$lib/gap/pomelli-client';
import { en, type TranslationKey } from './dictionaries/en';
import { vi } from './dictionaries/vi';
import { zh } from './dictionaries/zh';
import { ja } from './dictionaries/ja';
import { LOCALES, type LocaleCode, type LocaleMeta } from './types';

export { LOCALES, type LocaleCode, type LocaleMeta, type TranslationKey };

export const DICTIONARIES: Record<LocaleCode, Record<TranslationKey, string>> = {
	en,
	vi,
	zh,
	ja
};

const STORAGE_KEY = 'pomelli.locale';

function isLocaleCode(raw: string | null | undefined): raw is LocaleCode {
	return raw === 'en' || raw === 'vi' || raw === 'zh' || raw === 'ja';
}

function readInitialLocale(): LocaleCode {
	if (typeof window === 'undefined') return 'en';
	try {
		const saved = window.localStorage.getItem(STORAGE_KEY);
		if (isLocaleCode(saved)) return saved;
	} catch {
		// ignore storage restrictions
	}
	return 'en';
}

class I18nStore {
	locale = $state<LocaleCode>(readInitialLocale());

	get meta(): LocaleMeta {
		return LOCALES.find((l) => l.code === this.locale) ?? LOCALES[0];
	}

	get speechLang(): string {
		return this.meta.speechLang;
	}

	init() {
		if (typeof document !== 'undefined') {
			document.documentElement.lang = this.meta.htmlLang;
		}
	}

	setLocale(code: LocaleCode, persistRemote = true) {
		this.locale = code;
		const meta = LOCALES.find((l) => l.code === code) ?? LOCALES[0];
		if (typeof window !== 'undefined') {
			try {
				window.localStorage.setItem(STORAGE_KEY, code);
			} catch {
				// ignore
			}
		}
		if (typeof document !== 'undefined') {
			document.documentElement.lang = meta.htmlLang;
		}
		if (persistRemote) {
			void pomelliGap.setAppSetting('locale', code).catch(() => {});
		}
	}

	t(key: TranslationKey, vars?: Record<string, string | number>): string {
		const dict = DICTIONARIES[this.locale] ?? en;
		let text: string = dict[key] ?? en[key] ?? key;
		if (vars) {
			for (const [k, v] of Object.entries(vars)) {
				text = text.replaceAll(`{${k}}`, String(v));
			}
		}
		return text;
	}
}

export const i18n = new I18nStore();

export function t(key: TranslationKey, vars?: Record<string, string | number>): string {
	return i18n.t(key, vars);
}
