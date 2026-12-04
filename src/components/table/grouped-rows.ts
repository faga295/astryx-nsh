import { computed, type JSX } from "nsh";
import type { TableGroupedRowsPlugin, TableGroupHeader } from "astryx-nsh/native";

// Native reads this symbol on synthetic records when decoding the same data batch.
const headerMarker = Symbol("astryx.table.groupedRows.header");

export interface UseTableGroupedRowsConfig<T extends Record<string, unknown>> {
  data: T[];
  groupBy: (item: T) => string;
  collapsedGroups: ReadonlySet<string>;
  onToggleGroup: (groupKey: string) => void;
  renderGroupHeader?: (groupKey: string, count: number, collapsed: boolean) => JSX.Element;
  getRowKey?: (item: T) => string;
  groupOrder?: readonly string[];
}

export interface UseTableGroupedRowsResult<T extends Record<string, unknown>> {
  plugin: TableGroupedRowsPlugin;
  data: T[];
  idKey: (item: T) => string;
}

/** Group the supplied rows in first-seen or explicit order, keeping collapse state with the caller. */
export function useTableGroupedRows<T extends Record<string, unknown>>(
  config: UseTableGroupedRowsConfig<T>,
): UseTableGroupedRowsResult<T> {
  const headers = new WeakMap<object, string>();
  const flattened = computed(() => {
    const groups = new Map<string, T[]>();
    for (const item of config.data) {
      const key = config.groupBy(item);
      const members = groups.get(key);
      if (members) members.push(item);
      else groups.set(key, [item]);
    }
    const requested = config.groupOrder ?? [];
    const ordered = new Set(requested);
    const keys = [
      ...requested.filter(key => groups.has(key)),
      ...[...groups.keys()].filter(key => !ordered.has(key)),
    ];
    const rows: T[] = [];
    for (const groupKey of keys) {
      const members = groups.get(groupKey)!;
      const count = members.length;
      const collapsed = config.collapsedGroups.has(groupKey);
      const row = new Proxy({ groupKey, count, [headerMarker]: { groupKey, count, collapsed } }, {
        get(target, field, receiver) {
          return field in target ? Reflect.get(target, field, receiver) : "";
        },
      });
      headers.set(row, groupKey);
      // Upstream exposes a homogeneous T[]; only the group renderer receives these records.
      rows.push(row as unknown as T);
      if (!collapsed) {
        for (const member of members) rows.push(member);
      }
    }
    return rows;
  });
  const positions = computed(() => config.getRowKey ? undefined : new Map(flattened().map((row, i) => [row, i])));
  const renderHeader = computed(() => {
    const render = config.renderGroupHeader;
    return render ? (header: TableGroupHeader) => render(header.groupKey, header.count, header.collapsed) : null;
  });
  return {
    get data() { return flattened(); },
    idKey(item) {
      const group = headers.get(item);
      if (group !== undefined) return "__group_" + group;
      return config.getRowKey ? config.getRowKey(item) : String(positions()?.get(item) ?? -1);
    },
    plugin: {
      onToggleGroup: key => config.onToggleGroup(key),
      get renderGroupHeader() { return renderHeader(); },
    },
  };
}
