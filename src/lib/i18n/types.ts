export type LocaleCode = 'en' | 'vi' | 'zh' | 'ja';

export interface LocaleMeta {
	code: LocaleCode;
	short: string;
	label: string;
	nativeLabel: string;
	speechLang: string;
	htmlLang: string;
}

export const LOCALES: LocaleMeta[] = [
	{
		code: 'en',
		short: 'EN',
		label: 'English',
		nativeLabel: 'English',
		speechLang: 'en-US',
		htmlLang: 'en'
	},
	{
		code: 'vi',
		short: 'VI',
		label: 'Vietnamese',
		nativeLabel: 'Tiếng Việt',
		speechLang: 'vi-VN',
		htmlLang: 'vi'
	},
	{
		code: 'zh',
		short: 'CN',
		label: 'Chinese',
		nativeLabel: '中文',
		speechLang: 'zh-CN',
		htmlLang: 'zh-CN'
	},
	{
		code: 'ja',
		short: 'JP',
		label: 'Japanese',
		nativeLabel: '日本語',
		speechLang: 'ja-JP',
		htmlLang: 'ja'
	}
];

export type TranslationDict = Record<string, string>;
