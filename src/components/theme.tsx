import { View, type JSX } from "nsh";
import { ComponentIconProvider, Icon, type IconSize } from "astryx-nsh/native";

const iconNames = [
  "close", "chevronDown", "chevronLeft", "chevronRight", "chevronsLeft", "chevronsRight",
  "check", "success", "error", "warning", "info", "calendar", "clock", "externalLink",
  "menu", "moreHorizontal", "search", "upload", "arrowUp", "arrowDown", "arrowsUpDown",
  "funnel", "eyeSlash", "viewColumns", "copy", "checkDouble", "wrench", "stop", "microphone",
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

const renderRowExpand = Symbol("table-row-expand");

export function defineTheme<const V extends string = never>(theme: IconTheme<V>) {
  return {...theme, [renderRowExpand]: (expanded: boolean) => rowExpandIcon(theme, expanded)};
}

function rowExpandIcon<V extends string>(theme: IconTheme<V>, expanded: boolean): JSX.Element {
  const entry = theme.componentIcons?.["table-row-expand"];
  const request = typeof entry === "function" ? entry({expanded}) :
    typeof entry === "string" ? {icon: entry} : entry;
  if (request === null || request?.icon === null) return null;
  const name = request?.icon && iconNames.includes(request.icon) ? request.icon : "chevronRight";
  const size = request?.size && Object.hasOwn(points, request.size) ? request.size : "xsm";
  if (!theme.icons || !Object.hasOwn(theme.icons, name)) {
    return <Icon icon={name} size={size} />;
  }
  const art = theme.icons[name];
  const variant = request?.variant;
  const selected = variant !== undefined && theme.iconVariants?.includes(variant) ? {size, variant} : {size};
  return <View style={{width: points[size], height: points[size], flexShrink: 0,
    alignItems: "center", justifyContent: "center"}}>
    {typeof art === "function" ? art(selected) : art}
  </View>;
}

/** Supply component icon artwork within this subtree, including native tables. */
export function Theme(props: { theme: { [renderRowExpand](expanded: boolean): JSX.Element }; children?: JSX.Element }) {
  return <ComponentIconProvider renderRowExpand={expanded => () => props.theme[renderRowExpand](expanded)}>
    {props.children}
  </ComponentIconProvider>;
}
