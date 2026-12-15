import { computed } from "nsh";
import { Table as NativeTable, type TableProps as NativeTableProps } from "astryx-nsh/native";
import { orderedPlugins, type InstalledTablePlugin } from "./base-plugins";
import type { TableColumn } from "./column-widths";


type WebAttributeElement = {
  getAttribute(name: string): string | null;
  setAttribute(name: string, value: string): void;
  removeAttribute(name: string): void;
  closest(selector: string): WebAttributeElement | null;
};

type WebAttributeDocument = {
  documentElement?: {
    setAttribute?(name: string, value: string): void;
  };
  querySelectorAll(selector: string): ArrayLike<WebAttributeElement>;
};

type WebAttributeGlobal = {
  document?: WebAttributeDocument;
  frameElement?: { ownerDocument?: WebAttributeDocument } | null;
  MutationObserver?: new (callback: () => void) => {
    observe(target: object, options: Record<string, unknown>): void;
  };
};

let webAttributesInstalled = false;
let webAttributeObserver: unknown = null;

/**
 * Bridge semantic web attributes (`datetime`, `aria-sort`, `aria-posinset`,
 * `aria-setsize`) that the pinned Native Shell web runtime does not project
 * from a data-testid marker. Native platforms ignore the marker.
 */
function installWebAttributes(): void {
  if (webAttributesInstalled) return;
  const g = globalThis as unknown as WebAttributeGlobal;
  const doc = g.frameElement?.ownerDocument ?? g.document;
  if (!doc || typeof doc.querySelectorAll !== "function") return;
  webAttributesInstalled = true;
  const sync = () => {
    const nodes = doc.querySelectorAll("[data-testid]");
    for (let i = 0; i < nodes.length; i++) {
      const el = nodes[i];
      const id = el.getAttribute("data-testid") || "";
      if (id.startsWith("astryx-datetime:")) {
        const value = id.slice("astryx-datetime:".length);
        const target = el.closest("time") || el;
        if (value) target.setAttribute("datetime", value);
        else target.removeAttribute("datetime");
      } else if (id.startsWith("astryx-sort:")) {
        const state = id.slice("astryx-sort:".length);
        const header = el.closest("[role='columnheader']") || el.closest("th");
        if (!header) continue;
        if (state === "ascending" || state === "descending") {
          header.setAttribute("aria-sort", state);
        } else {
          header.removeAttribute("aria-sort");
        }
      } else if (id.startsWith("astryx-link-target:")) {
        const value = id.slice("astryx-link-target:".length);
        const anchor = el.closest("a");
        if (!anchor) continue;
        if (value) anchor.setAttribute("target", value);
        else anchor.removeAttribute("target");
      } else if (id.startsWith("astryx-link-rel:")) {
        const value = id.slice("astryx-link-rel:".length);
        const anchor = el.closest("a");
        if (!anchor) continue;
        if (value) anchor.setAttribute("rel", value);
        else anchor.removeAttribute("rel");
      } else if (id.startsWith("astryx-link-disabled:")) {
        const disabled = id.slice("astryx-link-disabled:".length) === "true";
        const link = el.closest("a,[role='link']");
        if (!link) continue;
        if (disabled) link.setAttribute("aria-disabled", "true");
        else link.removeAttribute("aria-disabled");
      } else if (id.startsWith("astryx-tree-item:")) {
        const rest = id.slice("astryx-tree-item:".length);
        const [pos, size] = rest.split(":");
        const item = el.closest("[role='treeitem']");
        if (!item) continue;
        if (pos) item.setAttribute("aria-posinset", pos);
        if (size) item.setAttribute("aria-setsize", size);
      }
    }
  };
  sync();
  const Observer = g.MutationObserver;
  if (typeof Observer === "function" && doc.documentElement) {
    const observer = new Observer(sync);
    observer.observe(doc.documentElement, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeFilter: ["data-testid"],
    });
    webAttributeObserver = observer;
  }
}

installWebAttributes();

export type TableProps<T extends Record<string, unknown> = Record<string, unknown>> =
  Omit<NativeTableProps, "data" | "columns" | "idKey" | "plugins"> & {
    plugins?: Record<string, InstalledTablePlugin<T>> | null;
    data?: T[] | null;
    columns?: TableColumn<T>[] | null;
    idKey?: string | ((row: T) => string | number) | null;
  };

type RecordTable = <T extends Record<string, unknown>>(props: TableProps<T>) => ReturnType<typeof NativeTable>;
const DataTable = NativeTable as RecordTable;

// The NSH prop observer tracks JavaScript reads before it hands the plugin
// record to native code. Read controlled plugin values inside that observer.
function readPlugins<T extends Record<string, unknown>>(plugins: readonly InstalledTablePlugin<T>[]): NonNullable<TableProps<T>["plugins"]> {
  return Object.fromEntries(plugins.map((plugin, key) => {
    if ("columnResize" in plugin) {
      const {columnWidths, minWidth, maxWidth, columns, onColumnResizeEnd} = plugin.columnResize;
      return [key, {columnResize: {columnWidths, minWidth, maxWidth, onColumnResizeEnd,
        columns: columns?.map(({key, width, resizable}) => ({key, width, resizable}))}}];
    }
    if ("loadCommand" in plugin) return [key, {
      scrollMarker: plugin.scrollMarker,
      hasMore: plugin.hasMore,
      isLoading: plugin.isLoading,
      onBlockViewportChange: plugin.onBlockViewportChange,
      onLoadingUnavailable: plugin.onLoadingUnavailable,
      loadCommand: plugin.loadCommand,
    }];
    if ("rowIndex" in plugin) return [key, plugin];
    if ("transformColumns" in plugin && !("bindColumnSettings" in plugin)) return [key, {transformColumns: plugin.transformColumns}];
    if ("activeColumnKeys" in plugin) return [key, { activeColumnKeys: plugin.activeColumnKeys }];
    if ("onToggleGroup" in plugin) return [key, { onToggleGroup: plugin.onToggleGroup, renderGroupHeader: plugin.renderGroupHeader }];
    if ("sortable" in plugin) return [key, { sortable: plugin.sortable }];
    return [key, plugin];
  }));
}

export function Table<T extends Record<string, unknown> = Record<string, unknown>>(props: TableProps<T>) {
  // NSH checks every host prop when any one changes. Track columns on their
  // own so updating data cannot recreate inline renderers and their focused cells.
  const source = computed(() => props.columns);
  const columns = computed(() => source()?.map(({ key, header, renderHeaderAfter, renderHeaderBelow, align, renderCell, width, sortable, resizable }) => ({
    key, header, renderHeaderAfter, renderHeaderBelow, align, renderCell, resizable,
    width: width && { type: width.type, value: width.value, minWidth: width.minWidth },
    sortable: sortable && typeof sortable === "object" ? { sortKey: sortable.sortKey } : sortable,
  })));
  // Native cells read projected render fields. A custom column transform also
  // receives the caller's actual objects, including its own column metadata.
  const columnSource = computed(() => {
    const original = source();
    return original && { transformColumns: () => original };
  });
  const ordered = computed(() => {
    const named = props.plugins;
    if (!named) return named;
    const base = Object.values(named).some(p => !("bindColumnSettings" in p) && "transformColumns" in p && typeof p.transformColumns === "function") && columnSource();
    return orderedPlugins<InstalledTablePlugin<T>>(base ? [base] : [], named);
  });
  const plugins = computed(() => {
    const current = ordered();
    return current && readPlugins(current);
  });
  return <DataTable {...props} columns={columns()} plugins={plugins()} />;
}
