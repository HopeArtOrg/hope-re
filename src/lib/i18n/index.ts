import en from "./locales/en.json";
import es from "./locales/es.json";
import ja from "./locales/ja.json";
import ko from "./locales/ko.json";
import vi from "./locales/vi.json";
import zh from "./locales/zh.json";

export type Messages = typeof en;

export type Locale = "en" | "vi" | "ja" | "zh" | "es" | "ko";

export const dictionaries: Record<Locale, Messages> = { en, vi, ja, zh, es, ko };

export function isLocale(value: string): value is Locale {
  return locales.some((locale) => locale.value === value);
}

export const locales: { value: Locale; label: string }[] = [
  { value: "en", label: "English" },
  { value: "vi", label: "Tiếng Việt" },
  { value: "ja", label: "日本語" },
  { value: "zh", label: "中文" },
  { value: "es", label: "Español" },
  { value: "ko", label: "한국어" },
];
