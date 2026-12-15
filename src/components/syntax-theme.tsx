import { colorScheme, context, effect, View, type JSX } from "nsh";
import {
  SyntaxTheme as NativeSyntaxTheme,
  type SyntaxThemeDefinition as NativeSyntaxThemeDefinition,
} from "astryx-nsh/native";

export const syntaxTokenDefaults = {
  "--color-syntax-keyword": "var(--color-text-accent)",
  "--color-syntax-string": "var(--color-text-green)",
  "--color-syntax-comment": "var(--color-text-secondary)",
  "--color-syntax-number": "var(--color-text-orange)",
  "--color-syntax-function": "var(--color-text-blue)",
  "--color-syntax-type": "var(--color-text-purple)",
  "--color-syntax-variable": "var(--color-text-primary)",
  "--color-syntax-operator": "var(--color-text-cyan)",
  "--color-syntax-constant": "var(--color-text-orange)",
  "--color-syntax-tag": "var(--color-text-red)",
  "--color-syntax-attribute": "var(--color-text-teal)",
  "--color-syntax-property": "var(--color-text-cyan)",
  "--color-syntax-punctuation": "var(--color-text-secondary)",
  "--color-syntax-background": "var(--color-background-muted)",
  "--color-syntax-added":
    "color-mix(in srgb, var(--color-success-muted) 25%, transparent)",
  "--color-syntax-removed":
    "color-mix(in srgb, var(--color-error-muted) 25%, transparent)",
  "--color-syntax-diff-header": "var(--color-background-muted)",
  "--color-syntax-added-marker": "var(--color-text-green)",
  "--color-syntax-removed-marker": "var(--color-text-red)",
} as const;

export type SyntaxTokenName = keyof typeof syntaxTokenDefaults;

export type DiffSyntaxThemeTokenKey =
  | "added"
  | "removed"
  | "diff-header"
  | "added-marker"
  | "removed-marker";

export type SyntaxThemeTokenKey =
  | "keyword"
  | "string"
  | "comment"
  | "number"
  | "function"
  | "type"
  | "variable"
  | "operator"
  | "constant"
  | "tag"
  | "attribute"
  | "property"
  | "punctuation"
  | "background"
  | DiffSyntaxThemeTokenKey;

export type SyntaxTokenValue = string | [light: string, dark: string];

export type SyntaxThemeTokenInput = Record<
  Exclude<SyntaxThemeTokenKey, DiffSyntaxThemeTokenKey>,
  SyntaxTokenValue
> &
  Partial<Record<DiffSyntaxThemeTokenKey, SyntaxTokenValue>>;

export type SyntaxThemeTokenMap = Record<
  Exclude<SyntaxThemeTokenKey, DiffSyntaxThemeTokenKey>,
  string
> &
  Partial<Record<DiffSyntaxThemeTokenKey, string>>;

export interface SyntaxThemeInput {
  name: string;
  tokens: SyntaxThemeTokenInput;
}

export interface SyntaxThemeDefinition {
  name: string;
  tokens: SyntaxThemeTokenMap;
  __inputTokens: SyntaxThemeTokenInput;
}

const CSS_PREFIX = "--color-syntax-";

function toCSSProperty(key: SyntaxThemeTokenKey): SyntaxTokenName {
  return (CSS_PREFIX + key) as SyntaxTokenName;
}

const ALL_SYNTAX_KEYS: SyntaxThemeTokenKey[] = (
  Object.keys(syntaxTokenDefaults) as SyntaxTokenName[]
).map((k) => k.slice(CSS_PREFIX.length) as SyntaxThemeTokenKey);

const MARKER_KEYS = new Set<SyntaxThemeTokenKey>([
  "added-marker",
  "removed-marker",
]);

function resolveTokenValue(value: SyntaxTokenValue): string {
  if (Array.isArray(value)) {
    return `light-dark(${value[0]}, ${value[1]})`;
  }
  return value;
}

function splitLightDark(value: string): [string, string] | null {
  if (!value.startsWith("light-dark(") || !value.endsWith(")")) {
    return null;
  }
  const inner = value.slice("light-dark(".length, -1);
  let depth = 0;
  for (let i = 0; i < inner.length; i++) {
    const ch = inner[i];
    if (ch === "(") depth++;
    else if (ch === ")") depth--;
    else if (ch === "," && depth === 0) {
      return [inner.slice(0, i).trim(), inner.slice(i + 1).trim()];
    }
  }
  return null;
}

function resolveSyntaxTokenForMode(
  value: SyntaxTokenValue,
  mode: "light" | "dark",
): string {
  if (Array.isArray(value)) {
    return mode === "dark" ? value[1] : value[0];
  }
  const pair = splitLightDark(value);
  if (pair) {
    return mode === "dark" ? pair[1] : pair[0];
  }
  return value;
}

/** Create a syntax theme definition, converting `[light, dark]` tuples to `light-dark()`. */
export function defineSyntaxTheme(
  input: SyntaxThemeInput,
): SyntaxThemeDefinition {
  const resolved: Partial<SyntaxThemeTokenMap> = {};
  for (const key of ALL_SYNTAX_KEYS) {
    const value = (
      input.tokens as Partial<Record<SyntaxThemeTokenKey, SyntaxTokenValue>>
    )[key];
    resolved[key] =
      value !== undefined
        ? resolveTokenValue(value)
        : MARKER_KEYS.has(key)
          ? "var(--color-syntax-punctuation)"
          : key === "diff-header"
            ? "transparent"
            : syntaxTokenDefaults[toCSSProperty(key)];
  }
  return {
    name: input.name,
    tokens: resolved as SyntaxThemeTokenMap,
    __inputTokens: { ...input.tokens },
  };
}

/** Generate CSS custom property entries for a syntax theme. */
export function syntaxThemeStyle(
  theme: SyntaxThemeDefinition,
): Record<string, string> {
  const vars: Record<string, string> = {};
  for (const key of ALL_SYNTAX_KEYS) {
    const value = theme.tokens[key];
    if (value !== undefined) {
      vars[toCSSProperty(key)] = value;
    }
  }
  return vars;
}

/** Format a syntax theme as CSS custom property declarations. */
export function syntaxThemeToCSS(theme: SyntaxThemeDefinition): string {
  return ALL_SYNTAX_KEYS.filter((key) => theme.tokens[key] !== undefined)
    .map((key) => `${toCSSProperty(key)}: ${theme.tokens[key]};`)
    .join("\n  ");
}

interface SyntaxThemeContextValue {
  readonly theme: SyntaxThemeDefinition;
}

const SyntaxThemeContext = context<SyntaxThemeContextValue | null>(null);

export interface UseSyntaxThemeReturn {
  name: string;
  mode: "light" | "dark";
  token: (name: SyntaxThemeTokenKey) => string;
  tokens: Record<SyntaxThemeTokenKey, string>;
}

const DIFF_TINTS: Record<"added" | "removed", Record<"light" | "dark", string>> = {
  added: {
    light: "rgba(188, 224, 187, 0.25)",
    dark: "rgba(144, 202, 144, 0.0598)",
  },
  removed: {
    light: "rgba(255, 196, 190, 0.25)",
    dark: "rgba(255, 152, 144, 0.0598)",
  },
};

function rgbaParts(value: string): [number, number, number, number] | null {
  const trimmed = value.trim();
  if (trimmed.startsWith("#")) {
    const hex = trimmed.slice(1);
    if (hex.length === 6 || hex.length === 8) {
      const r = parseInt(hex.slice(0, 2), 16);
      const g = parseInt(hex.slice(2, 4), 16);
      const b = parseInt(hex.slice(4, 6), 16);
      const a = hex.length === 8 ? parseInt(hex.slice(6, 8), 16) / 255 : 1;
      if ([r, g, b, a].every(Number.isFinite)) return [r, g, b, a];
    }
    if (hex.length === 3) {
      const r = parseInt(hex[0] + hex[0], 16);
      const g = parseInt(hex[1] + hex[1], 16);
      const b = parseInt(hex[2] + hex[2], 16);
      if ([r, g, b].every(Number.isFinite)) return [r, g, b, 1];
    }
  }
  const match = trimmed.match(
    /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?\s*\)$/i,
  );
  if (match) {
    const r = Number(match[1]);
    const g = Number(match[2]);
    const b = Number(match[3]);
    const a = match[4] === undefined ? 1 : Number(match[4]);
    if ([r, g, b, a].every(Number.isFinite)) return [r, g, b, a];
  }
  return null;
}

function mixWithTransparent(color: string, amount: number): string {
  const parsed = rgbaParts(color);
  if (!parsed) return color;
  const [r, g, b, a] = parsed;
  const alpha = Math.round(a * amount * 255) / 255;
  return `rgba(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)}, ${Number(alpha.toFixed(4))})`;
}

function concreteDiffToken(
  key: "added" | "removed",
  raw: string,
  mode: "light" | "dark",
): string {
  if (
    !raw ||
    raw.startsWith("color-mix(") ||
    raw.includes("var(--color-success-muted)") ||
    raw.includes("var(--color-error-muted)") ||
    raw.startsWith("var(")
  ) {
    return DIFF_TINTS[key][mode];
  }
  const parsed = rgbaParts(raw);
  if (!parsed) return raw;
  if (parsed[3] >= 0.999) return mixWithTransparent(raw, 0.25);
  return raw;
}

/** Read the active syntax theme's resolved tokens for the current appearance mode, or null. */
export function useSyntaxTheme(): UseSyntaxThemeReturn | null {
  const ctx = SyntaxThemeContext();
  if (!ctx) {
    return null;
  }
  const effectiveMode = colorScheme();
  const theme = ctx.theme;
  const resolved: Partial<Record<SyntaxThemeTokenKey, string>> = {};
  const inputs = theme.__inputTokens as
    | Partial<Record<SyntaxThemeTokenKey, SyntaxTokenValue>>
    | undefined;

  for (const key of ALL_SYNTAX_KEYS) {
    const input = inputs?.[key];
    if (input !== undefined) {
      resolved[key] = resolveSyntaxTokenForMode(input, effectiveMode);
    }
  }
  for (const key of ALL_SYNTAX_KEYS) {
    if (resolved[key] !== undefined) continue;
    const fallback = theme.tokens[key] ?? "";
    if (key === "added-marker" || key === "removed-marker") {
      resolved[key] = resolved.punctuation ?? fallback;
    } else if (key === "added" || key === "removed") {
      const raw = resolveSyntaxTokenForMode(
        theme.tokens[key] ?? syntaxTokenDefaults[toCSSProperty(key)],
        effectiveMode,
      );
      resolved[key] = concreteDiffToken(key, raw, effectiveMode);
    } else {
      resolved[key] = resolveSyntaxTokenForMode(fallback, effectiveMode);
    }
  }
  const tokens = resolved as Record<SyntaxThemeTokenKey, string>;
  return {
    name: theme.name,
    mode: effectiveMode,
    token: (name: SyntaxThemeTokenKey) => tokens[name] ?? "",
    tokens,
  };
}

export type SyntaxThemePresetId =
  | "one-dark-pro"
  | "dracula"
  | "monokai"
  | "nord"
  | "tokyo-night"
  | "catppuccin-mocha"
  | "github-dark"
  | "github-light"
  | "solarized-light"
  | "one-light"
  | "catppuccin-latte"
  | "tokyo-night-light";

export interface SyntaxThemeProps {
  theme: SyntaxThemeDefinition | SyntaxThemePresetId;
  children?: JSX.Element;
}

/** Resolve a syntax theme definition or built-in preset string ID to a `SyntaxThemeDefinition`. */
export function resolveSyntaxTheme(
  theme: SyntaxThemeDefinition | SyntaxThemePresetId,
): SyntaxThemeDefinition {
  if (typeof theme !== "string") {
    return theme;
  }
  const resolved = syntaxPresetsById[theme];
  if (!resolved) {
    throw new Error(
      `Unknown SyntaxTheme preset "${theme}". Expected one of: ${Object.keys(syntaxPresetsById).join(", ")}.`,
    );
  }
  return resolved;
}

let nextSyntaxThemeDomId = 0;

function applySyntaxThemeToDom(id: string, theme: SyntaxThemeDefinition): void {
  const root = globalThis as {
    document?: {
      querySelector?: (selector: string) => {
        setAttribute?: (name: string, value: string) => void;
        style?: { setProperty?: (name: string, value: string) => void };
      } | null;
    };
    parent?: {
      document?: {
        querySelector?: (selector: string) => {
          setAttribute?: (name: string, value: string) => void;
          style?: { setProperty?: (name: string, value: string) => void };
        } | null;
      };
    };
  };
  const doc = root.parent?.document ?? root.document;
  const el = doc?.querySelector?.(`[data-testid="${id}"]`);
  if (!el) return;
  el.setAttribute?.("data-astryx-syntax-theme", theme.name);
  for (const [key, value] of Object.entries(syntaxThemeStyle(theme))) {
    el.style?.setProperty?.(key, value);
  }
}

/** Apply a syntax theme to descendant CodeBlock and Markdown code surfaces. */
export function SyntaxTheme(props: SyntaxThemeProps): JSX.Element {
  const value: SyntaxThemeContextValue = {
    get theme() {
      return resolveSyntaxTheme(props.theme);
    },
  };
  const domId = `astryx-syntax-theme-${++nextSyntaxThemeDomId}`;
  const refresh = () => {
    applySyntaxThemeToDom(domId, resolveSyntaxTheme(props.theme));
  };
  effect(() => {
    const theme = resolveSyntaxTheme(props.theme);
    applySyntaxThemeToDom(domId, theme);
    const timer = setTimeout(() => applySyntaxThemeToDom(domId, theme), 0);
    return () => clearTimeout(timer);
  });
  const nativeProps = {
    get theme() {
      return resolveSyntaxTheme(props.theme) as unknown as NativeSyntaxThemeDefinition;
    },
    get children() {
      return (
        <View testID={domId} onLayout={refresh}>
          {props.children}
        </View>
      );
    },
  };
  return (
    <SyntaxThemeContext.Provider value={value}>
      {(NativeSyntaxTheme as unknown as (p: typeof nativeProps) => JSX.Element)(nativeProps)}
    </SyntaxThemeContext.Provider>
  );
}

/** One Dark Pro (Binaryify) — MIT */
export const oneDarkPro: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "one-dark-pro",
  tokens: {
    keyword: "#c678dd",
    string: "#98c379",
    comment: "#5c6370",
    number: "#d19a66",
    function: "#61afef",
    type: "#e5c07b",
    variable: "#e06c75",
    operator: "#56b6c2",
    constant: "#d19a66",
    tag: "#e06c75",
    attribute: "#d19a66",
    property: "#e06c75",
    punctuation: "#abb2bf",
    background: "#282c34",
  },
});

/** Dracula (Zeno Rocha) — MIT */
export const dracula: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "dracula",
  tokens: {
    keyword: "#ff79c6",
    string: "#f1fa8c",
    comment: "#6272a4",
    number: "#bd93f9",
    function: "#50fa7b",
    type: "#8be9fd",
    variable: "#f8f8f2",
    operator: "#ff79c6",
    constant: "#bd93f9",
    tag: "#ff79c6",
    attribute: "#50fa7b",
    property: "#66d9ef",
    punctuation: "#f8f8f2",
    background: "#282a36",
  },
});

/** Monokai (Wimer Hazenberg) — MIT */
export const monokai: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "monokai",
  tokens: {
    keyword: "#f92672",
    string: "#e6db74",
    comment: "#75715e",
    number: "#ae81ff",
    function: "#a6e22e",
    type: "#66d9ef",
    variable: "#f8f8f2",
    operator: "#f92672",
    constant: "#ae81ff",
    tag: "#f92672",
    attribute: "#a6e22e",
    property: "#66d9ef",
    punctuation: "#f8f8f2",
    background: "#272822",
  },
});

/** Nord (Arctic Ice Studio) — MIT */
export const nord: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "nord",
  tokens: {
    keyword: "#81a1c1",
    string: "#a3be8c",
    comment: "#616e88",
    number: "#b48ead",
    function: "#88c0d0",
    type: "#8fbcbb",
    variable: "#d8dee9",
    operator: "#81a1c1",
    constant: "#b48ead",
    tag: "#81a1c1",
    attribute: "#8fbcbb",
    property: "#88c0d0",
    punctuation: "#d8dee9",
    background: "#2e3440",
  },
});

/** Tokyo Night (enkia) — MIT */
export const tokyoNight: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "tokyo-night",
  tokens: {
    keyword: "#9d7cd8",
    string: "#9ece6a",
    comment: "#565f89",
    number: "#ff9e64",
    function: "#7aa2f7",
    type: "#2ac3de",
    variable: "#c0caf5",
    operator: "#89ddff",
    constant: "#ff9e64",
    tag: "#f7768e",
    attribute: "#bb9af7",
    property: "#73daca",
    punctuation: "#9abdf5",
    background: "#1a1b26",
  },
});

/** Catppuccin Mocha (Catppuccin contributors) — MIT */
export const catppuccinMocha: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "catppuccin-mocha",
  tokens: {
    keyword: "#cba6f7",
    string: "#a6e3a1",
    comment: "#6c7086",
    number: "#fab387",
    function: "#89b4fa",
    type: "#f9e2af",
    variable: "#cdd6f4",
    operator: "#89dceb",
    constant: "#fab387",
    tag: "#f38ba8",
    attribute: "#f9e2af",
    property: "#94e2d5",
    punctuation: "#bac2de",
    background: "#1e1e2e",
  },
});

/** GitHub Light (GitHub Primer team) — MIT */
export const githubLight: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "github-light",
  tokens: {
    keyword: "#cf222e",
    string: "#0a3069",
    comment: "#6e7781",
    number: "#0550ae",
    function: "#8250df",
    type: "#953800",
    variable: "#24292f",
    operator: "#cf222e",
    constant: "#0550ae",
    tag: "#116329",
    attribute: "#0550ae",
    property: "#0550ae",
    punctuation: "#24292f",
    background: "#ffffff",
  },
});

/** GitHub Dark (GitHub Primer team) — MIT */
export const githubDark: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "github-dark",
  tokens: {
    keyword: "#ff7b72",
    string: "#a5d6ff",
    comment: "#8b949e",
    number: "#79c0ff",
    function: "#d2a8ff",
    type: "#ffa657",
    variable: "#e6edf3",
    operator: "#ff7b72",
    constant: "#79c0ff",
    tag: "#7ee787",
    attribute: "#79c0ff",
    property: "#79c0ff",
    punctuation: "#c9d1d9",
    background: "#0d1117",
  },
});

/** Solarized Light (Ethan Schoonover) — MIT */
export const solarizedLight: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "solarized-light",
  tokens: {
    keyword: "#859900",
    string: "#2aa198",
    comment: "#93a1a1",
    number: "#d33682",
    function: "#268bd2",
    type: "#b58900",
    variable: "#657b83",
    operator: "#859900",
    constant: "#cb4b16",
    tag: "#268bd2",
    attribute: "#b58900",
    property: "#268bd2",
    punctuation: "#586e75",
    background: "#fdf6e3",
  },
});

/** One Light (GitHub / Atom team) — MIT */
export const oneLight: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "one-light",
  tokens: {
    keyword: "#a626a4",
    string: "#50a14f",
    comment: "#a0a1a7",
    number: "#986801",
    function: "#4078f2",
    type: "#c18401",
    variable: "#e45649",
    operator: "#0184bc",
    constant: "#986801",
    tag: "#e45649",
    attribute: "#986801",
    property: "#e45649",
    punctuation: "#383a42",
    background: "#fafafa",
  },
});

/** Catppuccin Latte (Catppuccin contributors) — MIT */
export const catppuccinLatte: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "catppuccin-latte",
  tokens: {
    keyword: "#8839ef",
    string: "#40a02b",
    comment: "#9ca0b0",
    number: "#fe640b",
    function: "#1e66f5",
    type: "#df8e1d",
    variable: "#4c4f69",
    operator: "#179299",
    constant: "#fe640b",
    tag: "#d20f39",
    attribute: "#df8e1d",
    property: "#179299",
    punctuation: "#6c6f85",
    background: "#eff1f5",
  },
});

/** Tokyo Night Light (enkia) — MIT */
export const tokyoNightLight: SyntaxThemeDefinition = defineSyntaxTheme({
  name: "tokyo-night-light",
  tokens: {
    keyword: "#8c4351",
    string: "#485e30",
    comment: "#9699a3",
    number: "#965027",
    function: "#34548a",
    type: "#166775",
    variable: "#343b58",
    operator: "#34548a",
    constant: "#965027",
    tag: "#8c4351",
    attribute: "#8f5e15",
    property: "#33635c",
    punctuation: "#343b58",
    background: "#d5d6db",
  },
});

export const darkSyntaxPresets = [
  oneDarkPro,
  dracula,
  monokai,
  nord,
  tokyoNight,
  catppuccinMocha,
  githubDark,
] as const;

export const lightSyntaxPresets = [
  githubLight,
  solarizedLight,
  oneLight,
  catppuccinLatte,
  tokyoNightLight,
] as const;

export const allSyntaxPresets = [
  ...darkSyntaxPresets,
  ...lightSyntaxPresets,
] as const;

const syntaxPresetsById: Record<string, SyntaxThemeDefinition> =
  Object.fromEntries(allSyntaxPresets.map((preset) => [preset.name, preset]));
