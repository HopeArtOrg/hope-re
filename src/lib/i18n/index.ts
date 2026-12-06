import en from "./locales/en.json";
import ja from "./locales/ja.json";
import vi from "./locales/vi.json";
import zh from "./locales/zh.json";

export type Messages = typeof en;

export type Locale = "en" | "vi" | "ja" | "zh";

export const dictionaries: Record<Locale, Messages> = { en, vi, ja, zh };

export function isLocale(value: string): value is Locale {
  return locales.some((locale) => locale.value === value);
}

export const locales: { value: Locale; label: string }[] = [
  { value: "en", label: "English" },
  { value: "vi", label: "Tiếng Việt" },
  { value: "ja", label: "日本語" },
  { value: "zh", label: "中文" },
];
