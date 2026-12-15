import { colorScheme, effect as _effect, signal as _signal, View, type JSX } from "nsh";
import {
  ComponentIconProvider,
  Icon,
  MediaTheme as NativeMediaTheme,
  Theme as NativeTheme,
  type IconSize,
  type MediaThemeFallback as NativeMediaThemeFallback,
  type MediaThemeMode as NativeMediaThemeMode,
  type MediaThemeProps as NativeMediaThemeProps,
  type ThemeMode as NativeThemeMode,
  type ThemeTokens as NativeThemeTokens,
} from "astryx-nsh/native";

export type MediaThemeFallback = NativeMediaThemeFallback;
export type MediaThemeMode = NativeMediaThemeMode;
export type MediaThemeProps = NativeMediaThemeProps;
export type ThemeMode = NativeThemeMode;
export type ThemeTokenValue = string | readonly [string, string];
export type ThemeTokenMap = Readonly<Record<string, ThemeTokenValue>>;

type DetectedMediaSide = "dark" | "light" | null;
let nextMediaThemeDomId = 0;

function parseCssColor(value: string): [number, number, number, number] | null {
  const trimmed = value.trim().toLowerCase();
  const match = trimmed.match(
    /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?\s*\)$/,
  );
  if (match) {
    const r = Number(match[1]);
    const g = Number(match[2]);
    const b = Number(match[3]);
    const a = match[4] === undefined ? 1 : Number(match[4]);
    if ([r, g, b, a].every(Number.isFinite)) return [r, g, b, a];
  }
  const srgb = trimmed.match(
    /^color\(srgb\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+))?\s*\)$/,
  );
  if (srgb) {
    const r = Number(srgb[1]) * 255;
    const g = Number(srgb[2]) * 255;
    const b = Number(srgb[3]) * 255;
    const a = srgb[4] === undefined ? 1 : Number(srgb[4]);
    if ([r, g, b, a].every(Number.isFinite)) return [r, g, b, a];
  }
  return null;
}

function detectMediaSurface(id: string): DetectedMediaSide {
  const g = globalThis as {
    document?: {
      querySelector?: (selector: string) => { parentElement?: unknown } | null;
      body?: unknown;
      defaultView?: {
        getComputedStyle?: (node: unknown) => {
          backgroundColor?: string;
          backgroundImage?: string;
        } | null;
      } | null;
    };
    parent?: {
      document?: {
        querySelector?: (selector: string) => { parentElement?: unknown } | null;
        body?: unknown;
        defaultView?: {
          getComputedStyle?: (node: unknown) => {
            backgroundColor?: string;
            backgroundImage?: string;
          } | null;
        } | null;
      };
    };
  };
  const doc = g.parent?.document ?? g.document;
  const view = doc?.defaultView;
  if (!doc || !view?.getComputedStyle) return null;
  const start = doc.querySelector?.(`[data-testid="${id}"]`);
  let node = start?.parentElement ?? null;
  const layers: Array<[number, number, number, number]> = [];
  const read = (target: unknown): [number, number, number, number] | null => {
    const style = view.getComputedStyle?.(target);
    const bg = style?.backgroundColor ?? "";
    const parsed = parseCssColor(bg);
    return parsed && parsed[3] > 0 ? parsed : null;
  };
  while (node) {
    const style = view.getComputedStyle?.(node);
    if (style?.backgroundImage && style.backgroundImage !== "none") return null;
    const parsed = read(node);
    if (parsed) {
      layers.push(parsed);
      if (parsed[3] >= 1) break;
    }
    node = (node as { parentElement?: unknown }).parentElement ?? null;
  }
  let base: [number, number, number, number] | null = null;
  if (layers.length > 0) {
    const last = layers[layers.length - 1];
    if (last[3] >= 1) {
      base = layers.pop() ?? null;
    }
  }
  if (!base) {
    const bodyColor = doc.body ? read(doc.body) : null;
    if (bodyColor && bodyColor[3] >= 1) base = bodyColor;
  }
  if (!base) {
    // If the only surfaces are translucent, composite them over white.
    if (layers.length === 0) return null;
    base = [255, 255, 255, 1];
  }
  let color = base;
  for (let index = layers.length - 1; index >= 0; index--) {
    const layer = layers[index];
    const alpha = layer[3];
    const dstAlpha = color[3];
    const outAlpha = alpha + dstAlpha * (1 - alpha);
    if (outAlpha <= 0) continue;
    color = [
      (layer[0] * alpha + color[0] * dstAlpha * (1 - alpha)) / outAlpha,
      (layer[1] * alpha + color[1] * dstAlpha * (1 - alpha)) / outAlpha,
      (layer[2] * alpha + color[2] * dstAlpha * (1 - alpha)) / outAlpha,
      outAlpha,
    ];
  }
  const linear = (channel: number): number => {
    const s = channel / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  const luminance =
    0.2126 * linear(color[0]) + 0.7152 * linear(color[1]) + 0.0722 * linear(color[2]);
  return luminance < 0.5 ? "dark" : "light";
}

/**
 * Inverted surface theme. Auto mode samples the painted parent surface on the
 * web and falls back to `fallback` where DOM styles cannot be read.
 */
export function MediaTheme(props: MediaThemeProps): JSX.Element {
  const seq = ++nextMediaThemeDomId;
  const domId = `astryx-media-theme-${seq}`;
  const measured = _signal<DetectedMediaSide>(null);
  const resolved = (): MediaThemeMode => {
    const mode = props.mode;
    if (mode !== "auto") return mode;
    return measured() ?? "auto";
  };
  const refresh = () => {
    if (props.mode !== "auto") return;
    const next = detectMediaSurface(domId);
    if (next) measured.set(next);
  };
  _effect(() => {
    void colorScheme();
    let cancelled = false;
    let rafId: number | null = null;
    const g = globalThis as {
      requestAnimationFrame?: (fn: () => void) => number;
      cancelAnimationFrame?: (handle: number) => void;
    };
    const tick = () => {
      if (cancelled) return;
      if (props.mode === "auto") {
        refresh();
      } else {
        measured.set(null);
      }
      if (typeof g.requestAnimationFrame === "function") {
        rafId = g.requestAnimationFrame(tick);
      }
    };
    tick();
    return () => {
      cancelled = true;
      if (rafId !== null && typeof g.cancelAnimationFrame === "function") {
        g.cancelAnimationFrame(rafId);
      }
    };
  });
  const children = props.children;
  const items = Array.isArray(children) ? children : children == null ? [] : [children];
  const output: JSX.Element[] = [];
  const makeSentinel = () => (
    <View
      testID={domId}
      style={{
        position: "absolute",
        width: 1,
        height: 1,
        opacity: 0,
        pointerEvents: "none",
      }}
      onLayout={refresh}
    />
  );
  output.push(
    (View as unknown as (p: Record<string, unknown>) => JSX.Element)({
      style: {
        position: "absolute",
        left: 0,
        top: 0,
        width: 0,
        height: 0,
        pointerEvents: "none",
      },
      children: () => (props.mode === "auto" ? makeSentinel() : null),
    }),
  );
  if (items.length === 0) {
    output.push(
      (NativeMediaTheme as unknown as (p: Record<string, unknown>) => JSX.Element)({
        get mode() {
          return resolved();
        },
        get fallback() {
          return props.fallback;
        },
        get children() {
          return null;
        },
      }),
    );
  } else {
    for (const child of items) {
      output.push(
        (NativeMediaTheme as unknown as (p: Record<string, unknown>) => JSX.Element)({
          get mode() {
            return resolved();
          },
          get fallback() {
            return props.fallback;
          },
          get children() {
            return child;
          },
        }),
      );
    }
  }
  return output as unknown as JSX.Element;
}

export {
  SyntaxTheme,
  allSyntaxPresets,
  catppuccinLatte,
  catppuccinMocha,
  darkSyntaxPresets,
  defineSyntaxTheme,
  dracula,
  githubDark,
  githubLight,
  lightSyntaxPresets,
  monokai,
  nord,
  oneDarkPro,
  oneLight,
  resolveSyntaxTheme,
  solarizedLight,
  syntaxThemeStyle,
  syntaxThemeToCSS,
  syntaxTokenDefaults,
  tokyoNight,
  tokyoNightLight,
  useSyntaxTheme,
  type DiffSyntaxThemeTokenKey,
  type SyntaxThemeDefinition,
  type SyntaxThemeInput,
  type SyntaxThemePresetId,
  type SyntaxThemeProps,
  type SyntaxThemeTokenInput,
  type SyntaxThemeTokenKey,
  type SyntaxThemeTokenMap,
  type SyntaxTokenName,
  type SyntaxTokenValue,
  type UseSyntaxThemeReturn,
} from "astryx-nsh/SyntaxTheme";

const iconNames = [
  "close", "chevronDown", "chevronLeft", "chevronRight", "chevronsLeft", "chevronsRight",
  "check", "success", "error", "warning", "info", "calendar", "clock", "externalLink",
  "menu", "moreHorizontal", "search", "upload", "arrowUp", "arrowDown", "arrowsUpDown",
  "funnel", "eyeSlash", "viewColumns", "copy", "checkDouble", "wrench", "stop", "microphone",
  "undo", "redo", "star", "bookmark", "notification", "tag", "download", "share", "delete",
  "rocket", "book", "code", "shield", "edit", "archive", "settings",
  "box", "home", "chart", "document", "users",
  "scissors", "cut", "clipboard", "paste", "arrowLeft", "bookmarkFilled",
  "speaker", "volume", "audio", "folder", "helpCircle", "help",
  "userCircle", "apps", "grid", "layoutGrid", "user", "person",
  "refresh", "rotateCcw", "thumbsUp", "thumbsDown", "drag",
] as const;
type IconName = typeof iconNames[number];
const points = { xsm: 12, sm: 16, md: 20, lg: 24 };

type IconRequest<V extends string> = Readonly<{ size: IconSize; variant?: V }>;
type SlotRequest<V extends string> = Partial<IconRequest<V>> & { readonly icon?: IconName | null };

export interface ComponentIconSlotMap {
  "table-row-expand": { readonly expanded: boolean };
}
export type ComponentIconMap<V extends string = never> = {
  [K in keyof ComponentIconSlotMap]?: IconName | null | SlotRequest<V> |
    ((state: ComponentIconSlotMap[K]) => SlotRequest<V> | null | undefined);
};

export interface IconTheme<V extends string = string> {
  name: string;
  /** Scoped theme token overrides: color strings or `[light, dark]` pairs. */
  tokens?: ThemeTokenMap;
  iconVariants?: readonly V[];
  icons?: Partial<Record<IconName, JSX.Element | ((request: IconRequest<V>) => JSX.Element)>>;
  componentIcons?: ComponentIconMap<V>;
}

interface ThemeRuntime {
  readonly customIcons: readonly IconName[];
  renderIcon(request: { readonly name: string; readonly size: IconSize; readonly variant?: string | null }): JSX.Element;
  renderRowExpand(expanded: boolean): JSX.Element;
}

const themeRuntimes = new WeakMap<object, ThemeRuntime>();

function runtimeFor(theme: unknown): ThemeRuntime | undefined {
  return theme != null && typeof theme === "object" ? themeRuntimes.get(theme) : undefined;
}

function customIconsFor(theme: unknown): readonly IconName[] {
  return runtimeFor(theme)?.customIcons ?? [];
}

/** A theme object created by `defineTheme()`. */
export type DefinedTheme<V extends string = string> = IconTheme<V>;

export function defineTheme<const V extends string = never>(theme: IconTheme<V>): DefinedTheme<V> {
  const icons = theme.icons;
  const customIcons = icons
    ? iconNames.filter((name) => Object.hasOwn(icons, name) && icons[name] !== undefined)
    : [];
  const runtime: ThemeRuntime = {
    customIcons,
    renderIcon: ({ name, size, variant }) =>
      iconNames.includes(name as IconName)
        ? renderArtwork(theme, name as IconName, size, (variant ?? undefined) as V | undefined)
        : null,
    renderRowExpand: (expanded) => rowExpandIcon(theme, expanded),
  };
  const defined: DefinedTheme<V> = { ...theme };
  themeRuntimes.set(defined, runtime);
  return defined;
}

function renderArtwork<V extends string>(
  theme: IconTheme<V>,
  name: IconName,
  size: IconSize,
  variant?: V,
): JSX.Element {
  if (!theme.icons || !Object.hasOwn(theme.icons, name) || theme.icons[name] === undefined) {
    return <Icon icon={name} size={size} />;
  }
  const art = theme.icons[name];
  const selected = variant !== undefined && theme.iconVariants?.includes(variant) ? { size, variant } : { size };
  return (
    <View
      style={{
        minWidth: points[size],
        minHeight: points[size],
        flexShrink: 0,
        alignItems: "center",
        justifyContent: "center",
      }}
    >
      {typeof art === "function" ? art(selected) : art}
    </View>
  );
}

function rowExpandIcon<V extends string>(theme: IconTheme<V>, expanded: boolean): JSX.Element {
  const entry = theme.componentIcons?.["table-row-expand"];
  const request = typeof entry === "function" ? entry({expanded}) :
    typeof entry === "string" ? {icon: entry} : entry;
  if (request === null || request?.icon === null) return null;
  const name = request?.icon && iconNames.includes(request.icon) ? request.icon : "chevronRight";
  const size = request?.size && Object.hasOwn(points, request.size) ? request.size : "xsm";
  return renderArtwork(theme, name, size, (request?.variant ?? undefined) as V | undefined);
}

export interface ThemeProps<V extends string = never> {
  /** Theme object from `defineTheme()`. Its tokens and icons apply to this subtree. */
  theme: DefinedTheme<V> | null;
  /** Scoped color mode. Defaults to `"system"`. */
  mode?: ThemeMode;
  /** Content rendered with this theme. */
  children?: JSX.Element;
}

/**
 * Supply custom icon and component slot artwork, scoped color mode, and theme
 * token overrides within this subtree.
 */
export function Theme<V extends string = never>(props: ThemeProps<V>): JSX.Element {
  const activeTheme = () => props.theme != null && runtimeFor(props.theme) != null;
  const themed = (child: JSX.Element | null | undefined) => (
    <NativeTheme
      mode={props.mode ?? "system"}
      tokens={(props.theme?.tokens ?? {}) as NativeThemeTokens}
    >
      <ComponentIconProvider
        customIcons={activeTheme() ? [...customIconsFor(props.theme)] : []}
        renderIcon={
          activeTheme()
            ? (request) => () => runtimeFor(props.theme)?.renderIcon(request) ?? null
            : undefined
        }
        renderRowExpand={
          activeTheme()
            ? (expanded) => () => runtimeFor(props.theme)?.renderRowExpand(expanded) ?? null
            : undefined
        }
      >
        {child}
      </ComponentIconProvider>
    </NativeTheme>
  );
  const children = props.children;
  const items = Array.isArray(children) ? children : children == null ? [] : [children];
  if (items.length === 0) return themed(null);
  if (items.length === 1) return themed(items[0]);
  return items.map((child) => themed(child)) as unknown as JSX.Element;
}
