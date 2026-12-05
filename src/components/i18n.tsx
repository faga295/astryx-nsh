import { context, type JSX } from "nsh";
import {
  InternationalizationProvider as NativeInternationalizationProvider,
  type TextDirection,
} from "astryx-nsh/native";

export type { TextDirection };

export type Locale = string;

export type CalendarSystem =
  | "gregory"
  | "iso8601"
  | "buddhist"
  | "chinese"
  | "coptic"
  | "dangi"
  | "ethioaa"
  | "ethiopic"
  | "hebrew"
  | "indian"
  | "islamic-civil"
  | "islamic-tbla"
  | "islamic-umalqura"
  | "japanese"
  | "persian"
  | "roc";

export interface MessageEntry {
  defaultMessage: string;
  description?: string;
}

export type Catalog = Record<string, MessageEntry>;

export type RuntimeCatalog = Readonly<Record<string, string>>;

export type MessagesByLocale = Record<Locale, Catalog>;

export type ProviderMessagesByLocale = Record<Locale, Catalog | RuntimeCatalog>;

export type Overrides = Partial<Record<Locale, Record<string, string>>>;

export type TranslatorFn = (
  key: string,
  values?: Record<string, unknown>,
) => string;

export interface Translator {
  format(
    message: string,
    values?: Record<string, unknown>,
    locale?: string,
  ): string;
}

export interface InternationalizationContextValue {
  locale: Locale;
  direction: "ltr" | "rtl";
  calendar?: CalendarSystem;
  messages: MessagesByLocale;
  overrides?: Overrides;
  translate: TranslatorFn;
}

export interface InternationalizationProviderProps {
  locale: Locale;
  messages?: ProviderMessagesByLocale;
  overrides?: Overrides;
  dir?: "ltr" | "rtl";
  calendar?: CalendarSystem;
  children?: JSX.Element;
}

const RIGHT_TO_LEFT_SCRIPTS = new Set([
  "adlm", "arab", "armi", "avst", "chrs", "cprt", "elym", "gara", "hatr",
  "hebr", "hung", "khar", "lydi", "mand", "mani", "mend", "merc", "mero",
  "narb", "nbat", "nkoo", "orkh", "ougr", "palm", "phli", "phlp", "phnx",
  "prti", "rohg", "samr", "sarb", "sidt", "sogd", "sogo", "syrc", "thaa",
  "yezi",
]);

const RIGHT_TO_LEFT_LANGUAGES = new Set([
  "ar", "dv", "fa", "ha", "he", "iw", "khw", "ks", "ku", "ps", "sd", "syr",
  "ug", "ur", "yi",
]);

const DEFAULT_ENGLISH_FALLBACK: RuntimeCatalog = {
  "@astryx.alertDialog.cancel": "Cancel",
  "@astryx.dialog.close": "Close",
  "@astryx.pagination.next": "Next",
  "@astryx.pagination.previous": "Previous",
  "@astryx.pagination.page": "Page {page}",
  "@astryx.pagination.pageAnnounce": "Page {current}",
  "@astryx.common.loading": "Loading",
  "@astryx.common.close": "Close",
  "@astryx.common.cancel": "Cancel",
  "@astryx.common.confirm": "Confirm",
};

/**
 * Determine the writing direction (`"ltr"` or `"rtl"`) for a BCP 47 locale tag.
 */
export function getLocaleDirection(locale: string): "ltr" | "rtl" {
  const trimmed = typeof locale === "string" ? locale.trim() : "";
  if (!trimmed) {
    return "ltr";
  }

  if (typeof Intl !== "undefined" && typeof Intl.Locale === "function") {
    try {
      const loc = new Intl.Locale(trimmed) as Intl.Locale & {
        getTextInfo?: () => { direction?: string };
        textInfo?: { direction?: string };
      };
      const direction = (loc.getTextInfo?.() ?? loc.textInfo)?.direction;
      if (direction === "rtl" || direction === "ltr") {
        return direction;
      }
      const maximized = loc.maximize();
      if (maximized.script) {
        return RIGHT_TO_LEFT_SCRIPTS.has(maximized.script.toLowerCase())
          ? "rtl"
          : "ltr";
      }
    } catch {
      // Fall through to deterministic BCP 47 subtag parsing.
    }
  }

  const parts = trimmed.split(/[-_]/).filter(Boolean);
  if (parts.length === 0) {
    return "ltr";
  }
  for (let i = 1; i < parts.length; i++) {
    const part = parts[i];
    if (part.length === 4 && /^[a-zA-Z]{4}$/.test(part)) {
      return RIGHT_TO_LEFT_SCRIPTS.has(part.toLowerCase()) ? "rtl" : "ltr";
    }
  }
  return RIGHT_TO_LEFT_LANGUAGES.has(parts[0].toLowerCase()) ? "rtl" : "ltr";
}

function canonicalizeTag(locale: Locale): string {
  if (typeof Intl !== "undefined" && typeof Intl.Locale === "function") {
    try {
      return new Intl.Locale(locale).baseName;
    } catch {
      // Fall back to manual normalization below.
    }
  }
  const parts = locale.trim().split(/[-_]/).filter(Boolean);
  return parts
    .map((part, index) => {
      if (index === 0) return part.toLowerCase();
      if (part.length === 4 && /^[a-zA-Z]{4}$/.test(part)) {
        return part[0].toUpperCase() + part.slice(1).toLowerCase();
      }
      if (part.length === 2 && /^[a-zA-Z]{2}$/.test(part)) {
        return part.toUpperCase();
      }
      return part;
    })
    .join("-");
}

function resolveLocaleChain(locale: Locale): Locale[] {
  const canonical = canonicalizeTag(locale) || locale;
  const parts = canonical.split("-").filter(Boolean);
  const chain: Locale[] = [];
  for (let i = parts.length; i > 0; i--) {
    chain.push(parts.slice(0, i).join("-"));
  }
  return chain;
}

function lookupCatalogForTag<T>(
  map: Partial<Record<Locale, T>> | undefined,
  tag: Locale,
): T | undefined {
  if (!map) return undefined;
  if (Object.hasOwn(map, tag)) {
    return map[tag];
  }
  const lower = tag.toLowerCase();
  for (const key of Object.keys(map)) {
    if (key.toLowerCase() === lower) {
      return map[key];
    }
  }
  return undefined;
}

function normalizeMessages(
  messages: ProviderMessagesByLocale | undefined,
): MessagesByLocale {
  if (!messages) return {};
  const result: MessagesByLocale = {};
  for (const [loc, catalog] of Object.entries(messages)) {
    const normalized: Catalog = {};
    for (const [key, entry] of Object.entries(catalog)) {
      normalized[key] =
        typeof entry === "string" ? { defaultMessage: entry } : entry;
    }
    result[loc] = normalized;
  }
  return result;
}

function interpolateMessage(
  template: string,
  values?: Record<string, unknown>,
): string {
  if (!values) {
    return template;
  }
  return template.replace(/\{([a-zA-Z0-9_.-]+)\}/g, (match, name: string) => {
    if (Object.hasOwn(values, name) && values[name] !== undefined) {
      return String(values[name]);
    }
    return match;
  });
}

function createTranslator(
  locale: Locale,
  messages?: ProviderMessagesByLocale,
  overrides?: Overrides,
): TranslatorFn {
  const chain = resolveLocaleChain(locale);
  const lookup: Record<string, string> = {};

  // 1-2. Per-locale overrides (most specific to least specific).
  if (overrides) {
    for (const tag of chain) {
      const catalog = lookupCatalogForTag(overrides, tag);
      if (catalog) {
        for (const [key, value] of Object.entries(catalog)) {
          if (lookup[key] === undefined && value != null) {
            lookup[key] = value;
          }
        }
      }
    }
  }

  // 3-4. Message catalogs (most specific to least specific).
  if (messages) {
    for (const tag of chain) {
      const catalog = lookupCatalogForTag(messages, tag);
      if (catalog) {
        for (const [key, entry] of Object.entries(catalog)) {
          const message =
            typeof entry === "string" ? entry : entry?.defaultMessage;
          if (lookup[key] === undefined && message != null) {
            lookup[key] = message;
          }
        }
      }
    }
  }

  return (key: string, values?: Record<string, unknown>): string => {
    const raw = lookup[key] ?? DEFAULT_ENGLISH_FALLBACK[key];
    if (raw === undefined) {
      return key;
    }
    return interpolateMessage(raw, values);
  };
}

const defaultContextValue: InternationalizationContextValue = {
  locale: "en",
  direction: "ltr",
  calendar: "gregory",
  messages: {},
  translate: createTranslator("en"),
};

export const InternationalizationContext =
  context<InternationalizationContextValue>(defaultContextValue);

export function InternationalizationProvider(
  props: InternationalizationProviderProps,
): JSX.Element {
  const value: InternationalizationContextValue = {
    get locale() {
      return props.locale;
    },
    get direction() {
      return props.dir ?? getLocaleDirection(props.locale);
    },
    get calendar() {
      return props.calendar ?? "gregory";
    },
    get messages() {
      return normalizeMessages(props.messages);
    },
    get overrides() {
      return props.overrides;
    },
    translate(key: string, values?: Record<string, unknown>): string {
      return createTranslator(
        props.locale,
        props.messages,
        props.overrides,
      )(key, values);
    },
  };

  return (
    <InternationalizationContext.Provider value={value}>
      <NativeInternationalizationProvider
        locale={props.locale}
        dir={props.dir}
        calendar={props.calendar}
      >
        {props.children}
      </NativeInternationalizationProvider>
    </InternationalizationContext.Provider>
  );
}

/** Read the active BCP 47 locale tag from the nearest provider (defaults to `"en"`). */
export function useLocale(): Locale {
  return InternationalizationContext().locale;
}

/** Read the active text direction (`"ltr"` | `"rtl"`) from the nearest provider. */
export function useDirection(): "ltr" | "rtl" {
  return InternationalizationContext().direction;
}

/** Return a translator function bound to the nearest provider's locale, messages, and overrides. */
export function useTranslator(): TranslatorFn {
  const ctx = InternationalizationContext();
  return (key: string, values?: Record<string, unknown>) =>
    ctx.translate(key, values);
}

/** Return a locale-aware collator bound to the nearest provider's locale. */
export function useCollator(options?: Intl.CollatorOptions): Intl.Collator {
  const locale = InternationalizationContext().locale;
  if (typeof Intl !== "undefined" && typeof Intl.Collator === "function") {
    return new Intl.Collator(locale, options);
  }
  return {
    compare: (a: string, b: string) => a.localeCompare(b),
    resolvedOptions: () =>
      ({
        locale,
        usage: options?.usage ?? "sort",
        sensitivity: options?.sensitivity ?? "variant",
        ignorePunctuation: options?.ignorePunctuation ?? false,
        collation: options?.collation ?? "default",
        numeric: options?.numeric ?? false,
        caseFirst: options?.caseFirst ?? "false",
      }) as Intl.ResolvedCollatorOptions,
  };
}
