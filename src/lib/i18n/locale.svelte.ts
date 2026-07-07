import { en, type MessageKey } from "./en";
import { ja } from "./ja";

export type Locale = "en" | "ja";

export const localeState = $state<{ current: Locale }>({ current: "en" });

const dictionaries = { en, ja } as const;

export function getLocale(): Locale {
  return localeState.current;
}

export function setLocale(next: Locale) {
  localeState.current = next;
  if (typeof document !== "undefined") {
    document.documentElement.lang = next;
  }
}

export function parseLocale(value: string): Locale {
  return value === "ja" ? "ja" : "en";
}

export function t(key: MessageKey, params?: Record<string, string | number>): string {
  const dict = dictionaries[localeState.current];
  let text = dict[key] ?? dictionaries.en[key] ?? key;
  if (params) {
    for (const [name, value] of Object.entries(params)) {
      text = text.replaceAll(`{${name}}`, String(value));
    }
  }
  return text;
}
