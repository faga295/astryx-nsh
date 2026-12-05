import { computed, type JSX } from "nsh";
import { Text, type TableRowIndexPlugin, type UseTableRowIndexConfig as NativeConfig } from "astryx-nsh/native";
import type { TableColumn } from "./column-widths";

export type UseTableRowIndexConfig<T extends Record<string, unknown> = Record<string, unknown>> =
  Omit<NativeConfig, "data" | "getRowKey"> & {data?: T[] | null; getRowKey?: ((item: T) => string) | null};

type ColumnKey = Pick<TableColumn, "key">;

interface RowIndexColumn<T extends Record<string, unknown>> extends TableColumn<T> {
  renderCell(item: T): JSX.Element;
}

export function useTableRowIndex<T extends Record<string, unknown> = Record<string, unknown>>(
  config: UseTableRowIndexConfig<T> = {},
) {
  const label = computed(() => config.label === undefined ? "#" : config.label);
  const startFrom = computed(() => config.startFrom ?? 1);
  const dataSource = computed(() => config.data);
  const rowKey = computed(() => config.getRowKey);
  const lookup = computed(() => {
    const data = dataSource();
    if (data == null) {
      const positions = new WeakMap<T, number>();
      return { positions, indexOf: (item: T) => positions.get(item) };
    }
    const getRowKey = rowKey();
    let reference: Map<T | string, number> | undefined;
    const keyOf = (row: T) => getRowKey ? getRowKey(row) : row;
    return {
      indexOf(item: T) {
        if (!reference) {
          const next = new Map<T | string, number>();
          data.forEach((row, index) => next.set(keyOf(row), index));
          reference = next;
        }
        return reference.get(keyOf(item));
      },
    };
  });
  const column = computed<RowIndexColumn<T>>(() => {
    const { indexOf } = lookup();
    const first = startFrom();
    return {
      key: "__rowIndex",
      header: label(),
      width: {type: "pixel", value: 48},
      align: "end",
      resizable: false,
      renderCell(item) {
        const index = indexOf(item);
        return index === undefined ? null : <Text type="code" size="sm" color="secondary" hasTabularNumbers>{index + first}</Text>;
      },
    };
  });
  // The native table owns numbering and measurement in a virtualized viewport.
  const rowIndex: TableRowIndexPlugin["rowIndex"] = {
    get label() { return label(); },
    get startFrom() { return startFrom(); },
    get data() { return dataSource(); },
    get getRowKey() {
      const key = rowKey();
      return key && ((row: Record<string, unknown>) => key(row as T));
    },
  };
  const plugin = {
    rowIndex,
    rowModel: "flat" as const,
    transformColumns<C extends ColumnKey>(columns: readonly C[]): [RowIndexColumn<T>, ...C[]] {
      return [column(), ...columns];
    },
    transformBodyCell<P, Context extends {readonly logicalIndex: number}>(props: P, cellColumn: ColumnKey, item: T, _index: number,
      _columns: readonly ColumnKey[], context?: Context) {
      if (cellColumn.key === "__rowIndex" && context) lookup().positions?.set(item, context.logicalIndex);
      return props;
    },
  };
  const { transformColumns } = plugin;
  Object.defineProperties(plugin, {
    rowIndex: {enumerable: false},
    rowIndexColumn: {get: () => plugin.transformColumns === transformColumns ? column() : undefined},
    bindRowIndex: {value: (target: {update(index: unknown): void}) => () => target.update(plugin)},
    renderIndexCell: {value: ({item, logicalIndex}: {item: T; logicalIndex: number}) => () => {
      lookup().positions?.set(item, logicalIndex);
      return column().renderCell(item);
    }},
  });
  return plugin;
}
