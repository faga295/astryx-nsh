import { computed, effect, signal, untracked, windowSize, type JSX, type ViewRef } from "nsh";
import {
  BaseTypeahead as NativeBaseTypeahead, Typeahead as NativeTypeahead, TypeaheadItem as NativeTypeaheadItem, Tokenizer as NativeTokenizer, TypeaheadResultList,
  type BaseTypeaheadMenu as NativeMenu, type BaseTypeaheadListboxMenuInfo,
  type BaseTypeaheadProps as NativeBaseProps, type TypeaheadProps as NativeTypeaheadProps, type TokenizerProps as NativeTokenizerProps,
  type SearchableItem, type SearchSource, type TokenizerChange, type TypeaheadItemProps as NativeItemProps,
} from "astryx-nsh/native";

export { createStaticSource, TypeaheadResultList } from "astryx-nsh/native";
export type {
  BaseTypeaheadDialogMenuInfo, BaseTypeaheadHandle, BaseTypeaheadListboxMenuInfo,
  TokenizerHandle, TokenizerRef, TokenizerPresentation, TokenizerOverflowBehavior,
  TokenizerSize, TokenizerStatus, TokenizerStatusType, TokenizerChange,
  SearchSource, SearchableItem, StaticSearchSource, CreateStaticSourceOptions,
  TypeaheadResultListProps, TypeaheadSize, TypeaheadStatus, TypeaheadStatusType,
} from "astryx-nsh/native";

export type BaseTypeaheadMenu =
  | {role: "listbox"; render?: (info: BaseTypeaheadListboxMenuInfo) => JSX.Element; listbox?: JSX.Element}
  | Extract<NativeMenu, {role: "dialog"}>;

export type TypeaheadItemProps<T extends SearchableItem = SearchableItem> =
  Omit<NativeItemProps, "item"> & {item: T};
export const TypeaheadItem: <T extends SearchableItem>(props: TypeaheadItemProps<T>) => JSX.Element = NativeTypeaheadItem;

export interface SearchContext<T extends SearchableItem = SearchableItem> {
  update(items: T[]): void;
}

type SearchProps<T extends SearchableItem> = {
  menu?: BaseTypeaheadMenu | null;
  searchSource: SearchSource<T>;
  renderItem?: ((item: T) => JSX.Element) | null;
};

export type BaseTypeaheadProps<T extends SearchableItem = SearchableItem> =
  Omit<NativeBaseProps, keyof SearchProps<T> | "__externalSourceLifetime" | "value" | "onChange" | "anchorRef" | "anchorWidth" | "__queryEntries" | "style"> & SearchProps<T> & {
    "aria-label"?: string;
    xstyle?: NativeBaseProps["inputXStyle"];
    style?: NativeBaseProps["inputXStyle"];
    __queryEntries?: (query: string, results: T[]) => T[];
    anchorRef?: ViewRef | {readonly current: ViewRef | null} | null;
    value: T | null;
    onChange: (item: T | null) => void;
  };

export type TypeaheadProps<T extends SearchableItem = SearchableItem> =
  Omit<NativeTypeaheadProps, keyof SearchProps<T> | "__externalSourceLifetime" | "value" | "onChange"> & SearchProps<T> & {
    value?: T | null;
    onChange?: (item: T | null) => void;
  };

export type TokenizerProps<T extends SearchableItem = SearchableItem> =
  Omit<NativeTokenizerProps, keyof SearchProps<T> | "__externalSourceLifetime" | "value" | "onChange" | "renderToken"> & SearchProps<T> & {
    value: T[];
    onChange?: ((items: T[], change: TokenizerChange<T>) => void) | null;
    renderToken?: ((item: T, remove: Parameters<NonNullable<NativeTokenizerProps["renderToken"]>>[1]) => JSX.Element) | null;
  };

// The native host can outlive its TSX owner. Release this owner's source at
// replacement or unmount, including when the field never opened a popup.
function ownSource(read: () => Pick<SearchSource, "cancel"> | null) {
  effect(() => {
    const source = read();
    return () => source?.cancel?.();
  });
}

function warnCustomListbox(message: string) {
  if (typeof process === "undefined" || process.env?.NODE_ENV !== "production") {
    console.warn(message);
  }
}

// The native field owns the options and keyboard cursor. A projection node lets
// the caller place that list anywhere among the renderer's JSX children.
function projectMenu(props: {menu?: BaseTypeaheadMenu | null}) {
  return computed((): NativeMenu | null | undefined => {
    const menu = props.menu;
    if (menu?.role !== "listbox") return menu;
    if (!menu.render) return {role: "listbox"};
    return {
      role: "listbox",
      render: menu.render,
      listbox: menu.listbox ?? <TypeaheadResultList />,
      __warn: warnCustomListbox,
    } as NativeMenu;
  });
}

// Native search retains each JS item through rendering and selection callbacks.
type WithNativeMenu<P> = Omit<P, "menu"> & {menu?: NativeMenu | null; __externalSourceLifetime: boolean};
const TypedTypeahead = NativeTypeahead as <T extends SearchableItem>(props: WithNativeMenu<TypeaheadProps<T>>) => JSX.Element;
const TypedTokenizer = NativeTokenizer as <T extends SearchableItem>(props: WithNativeMenu<TokenizerProps<T>>) => JSX.Element;

type NativeBaseControlProps<T extends SearchableItem> = Omit<WithNativeMenu<BaseTypeaheadProps<T>>, "anchorRef"> &
  Pick<NativeBaseProps, "anchorRef" | "anchorWidth">;
const TypedBase = NativeBaseTypeahead as <T extends SearchableItem>(props: NativeBaseControlProps<T>) => JSX.Element;

export function BaseTypeahead<T extends SearchableItem = SearchableItem>(props: BaseTypeaheadProps<T>) {
  ownSource(() => props.searchSource);
  const menu = projectMenu(props);
  const anchorRef = computed(() => props.anchorRef);
  const open = signal(false);
  const queryTick = signal(0);
  const node = signal<ViewRef | null>(null);
  const width = signal<number | null>(null);
  effect(() => {
    const ref = anchorRef();
    const current = () => (ref && "current" in ref ? ref.current : ref ?? null);
    const target = current();
    if (untracked(node) !== target) {
      node.set(target);
      width.set(null);
    }
    if (!ref) return;
    const visible = open();
    windowSize();
    queryTick();

    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    async function measure() {
      const target = current();
      const bounds = await target?.measure();
      if (!active) return;
      if (target === current()) {
        const nextNode = bounds ? target : null;
        const nextWidth = bounds?.bounds.size.width ?? null;
        if (untracked(node) !== nextNode) node.set(nextNode);
        if (untracked(width) !== nextWidth) width.set(nextWidth);
      }
      if (visible) timer = setTimeout(measure, 100);
    }
    if (target) void measure();
    else queueMicrotask(measure);
    return () => {
      active = false;
      if (timer !== undefined) clearTimeout(timer);
    };
  });
  return <TypedBase {...props} __externalSourceLifetime label={props["aria-label"] ?? props.label} menu={menu()}
    style={undefined} inputXStyle={[props.inputXStyle, props.xstyle, props.style]}
    anchorRef={node()} anchorWidth={width()} onChangeQuery={value => {
      queryTick.update(n => n + 1);
      props.onChangeQuery?.(value);
    }} onOpenChange={shown => {
      open.set(shown);
      props.onOpenChange?.(shown);
    }} />;
}

export function Typeahead<T extends SearchableItem = SearchableItem>(props: TypeaheadProps<T>) {
  ownSource(() => props.searchSource);
  const menu = projectMenu(props);
  return <TypedTypeahead {...props} __externalSourceLifetime menu={menu()} />;
}

export function Tokenizer<T extends SearchableItem = SearchableItem>(props: TokenizerProps<T>) {
  const selectedIds = computed(() => JSON.stringify(props.value.map(item => item.id)));
  const full = computed(() => props.maxEntries != null && props.value.length >= props.maxEntries);
  ownSource(() => {
    if (full()) return null;
    selectedIds();
    return props.searchSource;
  });
  const menu = projectMenu(props);
  return <TypedTokenizer {...props} __externalSourceLifetime menu={menu()} />;
}
