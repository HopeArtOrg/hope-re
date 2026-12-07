import type { Locale, Messages } from "$lib/i18n";

import { LazyStore } from "@tauri-apps/plugin-store";

import { dictionaries } from "$lib/i18n";

const SUPPORTED_LOCALES: Locale[] = ["en", "vi", "ja", "zh", "es", "ko"];

type MessageTree = { [key: string]: string | MessageTree };

const store = new LazyStore("settings.json");

function isMessageTree(value: string | MessageTree): value is MessageTree {
  return typeof value === "object";
}

function isSupportedLocale(value: string): value is Locale {
  return SUPPORTED_LOCALES.some((locale) => locale === value);
}

function detectLocale(): Locale {
  const language = globalThis.navigator?.language ?? "en";
  const candidate = language.slice(0, 2).toLowerCase();

  return isSupportedLocale(candidate) ? candidate : "en";
}

let locale = $state<Locale>(detectLocale());

function applyLocale(value: Locale) {
  if (globalThis.document) {
    globalThis.document.documentElement.lang = value;
  }
}

function resolveMessage(dictionary: Messages, key: string): string | undefined {
  let node: string | MessageTree = dictionary;

  for (const part of key.split(".")) {
    if (!isMessageTree(node)) return undefined;

    const next: string | MessageTree | undefined = node[part];

    if (next === undefined) return undefined;

    node = next;
  }

  return isMessageTree(node) ? undefined : node;
}

export function t(key: string, params?: Record<string, string | number>): string {
  let message = resolveMessage(dictionaries[locale], key);

  if (message === undefined) {
    message = resolveMessage(dictionaries.en, key);
  }

  if (message === undefined) {
    return key;
  }

  if (!params) {
    return message;
  }

  return message.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = params[name];

    return value === undefined ? match : String(value);
  });
}

export function useI18n() {
  async function initLocale() {
    try {
      const savedLocale = await store.get<Locale>("locale");

      if (savedLocale && SUPPORTED_LOCALES.includes(savedLocale)) {
        locale = savedLocale;
      }

      applyLocale(locale);
    } catch (error) {
      console.error("Failed to load locale:", error);
      applyLocale(locale);
    }
  }

  function getLocale(): Locale {
    return locale;
  }

  async function setLocale(newLocale: Locale) {
    try {
      locale = newLocale;
      applyLocale(newLocale);
      await store.set("locale", newLocale);
    } catch (error) {
      console.error("Failed to save locale:", error);
    }
  }

  return {
    initLocale,
    getLocale,
    setLocale,
  };
}
