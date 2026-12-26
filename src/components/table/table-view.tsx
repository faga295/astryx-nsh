import { computed } from "nsh";
import { Table as NativeTable, type TableProps as NativeTableProps } from "astryx-nsh/native";
import { orderedPlugins, type InstalledTablePlugin } from "./base-plugins";
import {
  describeTableAccessibilitySource,
  resolveTableAccessibility,
  type TableAccessibilityModule,
} from "./accessibility";
import type { TableColumn } from "./column-widths";


import "../web-attributes";

declare const process: { env?: { NODE_ENV?: string } } | undefined;

export type TableProps<T extends Record<string, unknown> = Record<string, unknown>> =
  Omit<NativeTableProps, "data" | "columns" | "idKey" | "plugins" | "accessibility"> & {
    plugins?: Record<string, InstalledTablePlugin<T>> | null;
    data?: T[] | null;
    columns?: TableColumn<T>[] | null;
    idKey?: string | ((row: T) => string | number) | null;
    accessibility?: TableAccessibilityModule | null;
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
    sortable:
      sortable && typeof sortable === "object"
        ? {
            sortKey: sortable.sortKey,
            ...(sortable.buttonDataAttributes !== undefined
              ? { buttonDataAttributes: sortable.buttonDataAttributes }
              : {}),
          }
        : sortable,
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
  const accessibility = computed(() => {
    const value = props.accessibility;
    const pluginList = ordered() ?? [];
    if (typeof process === "undefined" || process.env?.NODE_ENV !== "production") {
      const warning = describeTableAccessibilitySource(value, pluginList);
      if (warning) {
        console.warn(`Table: ${warning}`);
      }
    }
    return resolveTableAccessibility(value, pluginList) ?? undefined;
  });
  return <DataTable {...props} columns={columns()} plugins={plugins()} accessibility={accessibility()} />;
}
