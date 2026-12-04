import {context, cleanup, effect, signal, type JSX, type ViewRef} from "nsh";
import {
  CommandPalette as NativePalette, type CommandPaletteProps as NativeProps,
  CommandPaletteInput as NativeInput, type CommandPaletteInputProps as NativeInputProps,
  CommandPaletteItem as NativeItem, type CommandPaletteItemProps as NativeItemProps,
  type CommandPaletteSnapshot, type CommandPaletteActions, type SearchableItem, type SearchSource,
} from "astryx-nsh/native";

export {
  CommandPaletteEmpty, CommandPaletteFooter, CommandPaletteGroup,
  CommandPaletteList,
} from "astryx-nsh/native";
export type {
  CommandPaletteEmptyProps, CommandPaletteFooterProps, CommandPaletteGroupProps,
  CommandPaletteListProps, CommandPaletteOption,
} from "astryx-nsh/native";

type AriaBoolean = boolean | "true" | "false";

type ItemRef = ((node: ViewRef | undefined) => void) | { current: ViewRef | null } | null;
export type CommandPaletteItemProps = Omit<NativeItemProps, "ref"> & {
  "aria-label"?: string;
  ref?: ItemRef;
};

export function CommandPaletteItem(props: CommandPaletteItemProps) {
  const bindRef = (node: ViewRef | undefined) => {
    const target = props.ref;
    if (typeof target === "function") target(node);
    else if (target && typeof target === "object" && "current" in target) target.current = node ?? null;
  };
  return <NativeItem {...props} ref={bindRef} accessibilityLabel={props["aria-label"] ?? props.accessibilityLabel} />;
}

export type CommandPaletteInputProps = Omit<NativeInputProps, "role"> & {
  role?: NativeInputProps["role"] | "searchbox";
  "aria-label"?: string;
  "aria-expanded"?: AriaBoolean;
  "aria-haspopup"?: AriaBoolean | "listbox" | "menu" | "tree" | "grid" | "dialog";
  "aria-autocomplete"?: "inline" | "list" | "both" | "none";
  "aria-controls"?: string;
  "aria-owns"?: string;
  "aria-activedescendant"?: string;
};

export function CommandPaletteInput(props: CommandPaletteInputProps) {
  const has = (key: keyof CommandPaletteInputProps) => Object.hasOwn(props, key);
  // A supplied attribute still belongs to the caller while its value is undefined.
  const ownsPopup = () => props.role === "combobox" || has("aria-expanded") ||
    has("aria-controls") || has("aria-activedescendant") || has("aria-owns") || has("aria-autocomplete") ||
    (has("aria-haspopup") && props["aria-haspopup"] !== false && props["aria-haspopup"] !== "false");
  function role(): NativeInputProps["role"] {
    if (has("role")) return props.role === "searchbox" ? "search" : props.role ?? "none";
    return ownsPopup() ? "combobox" : "search";
  }
  function popup(): NativeInputProps["popup"] {
    if (props.popup !== undefined) return props.popup;
    const owns = ownsPopup();
    if (!owns && !has("aria-haspopup")) return undefined;
    const expanded = props["aria-expanded"];
    return {
      expanded: has("aria-expanded") ? (expanded === undefined ? undefined : expanded === true || expanded === "true") : owns || undefined,
      hasListbox: has("aria-haspopup") ? props["aria-haspopup"] === "listbox" : undefined,
    };
  }
  return <NativeInput {...props} role={role()} popup={popup()} label={props["aria-label"] ?? props.label} />;
}

type PaletteKeyEvent = {
  key: string; defaultPrevented?: boolean; isComposing?: boolean; keyCode?: number;
  ctrlKey?: boolean; metaKey?: boolean; altKey?: boolean; shiftKey?: boolean;
  nativeEvent?: {isComposing?: boolean; keyCode?: number}; preventDefault?: () => void;
};

export interface CommandPaletteContextValue {
  readonly search: string;
  setSearch(search: string): void;
  readonly value: string;
  setValue(value: string): void;
  readonly listId: string;
  readonly highlightedIndex: number;
  setHighlightedIndex(index: number): void;
  getItemId(index: number): string;
  readonly selectableItems: {value: string; label?: string; disabled?: boolean}[];
  readonly searchResults: SearchableItem[];
  selectItem(value: string): void;
  onKeyDown(event: PaletteKeyEvent): void;
  onClose(): void;
  readonly isOpen: boolean;
  readonly isBusy: boolean;
}

const current = context<CommandPaletteContextValue | null>(null);
let nextPaletteId = 0;

/** Read the nearest palette in a custom input, option renderer or footer. */
export function useCommandPaletteContext(): CommandPaletteContextValue | null {
  return current();
}

export type CommandPaletteProps<T extends SearchableItem = SearchableItem> =
  Omit<NativeProps, "searchSource" | "renderItem" | "__externalSourceLifetime" | "onContextChange"> & {
    searchSource: SearchSource<T>;
    renderItem?: ((item: T, selected: boolean) => JSX.Element) | null;
    onContextChange?: ((snapshot: CommandPaletteSnapshot) => void) | null;
  };

// The native renderer returns the same item object that the caller's source supplied.
const TypedNative = NativePalette as <T extends SearchableItem>(
  props: Omit<CommandPaletteProps<T>, "onContextChange"> & {
    __externalSourceLifetime: boolean;
    onContextChange?: NativeProps["onContextChange"];
  }
) => JSX.Element;

export function CommandPalette<T extends SearchableItem = SearchableItem>(props: CommandPaletteProps<T>) {
  effect(() => {
    if (props.isOpen) {
      const source = props.searchSource;
      return () => source.cancel?.();
    }
  });
  const listId = props.contextListId ?? "astryx-command-list-" + ++nextPaletteId;
  const state = signal<CommandPaletteSnapshot | null>(null);
  let actions: CommandPaletteActions | undefined;
  let mounted = true;
  const pending: ((target: CommandPaletteActions) => void)[] = [];
  function dispatch(run: (target: CommandPaletteActions) => void) {
    if (!mounted) return;
    if (actions) run(actions);
    else pending.push(run);
  }
  function publish(snapshot: CommandPaletteSnapshot, target: CommandPaletteActions) {
    if (!mounted) return;
    actions = target;
    for (const run of pending.splice(0)) run(target);
    state.set(snapshot);
    props.onContextChange?.(snapshot);
  }
  cleanup(() => { mounted = false; actions = undefined; pending.length = 0; });
  const setValue = (value: string) => dispatch(target => target.setValue(value));
  const value: CommandPaletteContextValue = {
    listId,
    getItemId: index => listId + "-item-" + index,
    get search() { return state()?.search ?? ""; },
    get value() { return state()?.value ?? props.value ?? ""; },
    get highlightedIndex() { return state()?.highlightedIndex ?? -1; },
    get selectableItems() { return state()?.selectableItems ?? []; },
    get searchResults() { return state()?.searchResults ?? []; },
    get isOpen() { return props.isOpen; },
    get isBusy() { return state()?.isBusy ?? false; },
    setSearch: query => dispatch(target => target.setSearch(query)),
    setValue,
    selectItem: setValue,
    setHighlightedIndex: index => dispatch(target => target.setHighlightedIndex(index)),
    onClose: () => dispatch(target => target.close()),
    onKeyDown(event) {
      if (event.defaultPrevented || event.isComposing || event.nativeEvent?.isComposing ||
          event.keyCode === 229 || event.nativeEvent?.keyCode === 229) return;
      const key = event.key;
      const modified = Boolean(event.ctrlKey || event.metaKey || event.altKey);
      switch (key) {
        case "Tab":
          if (modified) return;
          dispatch(target => target.setHighlightedIndex(-1));
          return;
        case "Escape":
          if (modified || !props.isInline) return;
          break;
        case "Enter":
          if (modified) return;
          break;
        case "ArrowDown":
        case "ArrowUp":
        case "PageDown":
        case "PageUp":
          if (modified || event.shiftKey) return;
          break;
        default:
          return;
      }
      event.preventDefault?.();
      dispatch(target => target.keyDown(key));
    },
  };
  return <current.Provider value={value}>
    <TypedNative {...props} __externalSourceLifetime contextListId={listId} onContextChange={publish} />
  </current.Provider>;
}
