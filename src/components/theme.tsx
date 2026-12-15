import { View, type JSX } from "nsh";
import {
  ComponentIconProvider,
  Icon,
  MediaTheme,
  type IconSize,
  type MediaThemeFallback,
  type MediaThemeMode,
  type MediaThemeProps,
} from "astryx-nsh/native";

export { MediaTheme };
export type { MediaThemeFallback, MediaThemeMode, MediaThemeProps };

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
  iconVariants?: readonly V[];
  icons?: Partial<Record<IconName, JSX.Element | ((request: IconRequest<V>) => JSX.Element)>>;
  componentIcons?: ComponentIconMap<V>;
}

const themeRuntime = Symbol("astryx-theme");

interface ThemeRuntime {
  readonly customIcons: readonly IconName[];
  renderIcon(request: { readonly name: string; readonly size: IconSize; readonly variant?: string | null }): JSX.Element;
  renderRowExpand(expanded: boolean): JSX.Element;
}

export function defineTheme<const V extends string = never>(theme: IconTheme<V>) {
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
  return { ...theme, [themeRuntime]: runtime };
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

/** Supply custom icon and component slot artwork within this subtree. */
export function Theme(props: { theme: { readonly [themeRuntime]: ThemeRuntime }; children?: JSX.Element }) {
  return (
    <ComponentIconProvider
      customIcons={[...props.theme[themeRuntime].customIcons]}
      renderIcon={(request) => () => props.theme[themeRuntime].renderIcon(request)}
      renderRowExpand={(expanded) => () => props.theme[themeRuntime].renderRowExpand(expanded)}
    >
      {props.children}
    </ComponentIconProvider>
  );
}
