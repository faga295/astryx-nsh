import { computed, locale, signal, untracked } from "nsh";
import {
  tableCollationRanks, useTableSortable as nativeSortable,
  type TableSortState, type TableSortablePlugin, type UseTableSortableConfig,
} from "astryx-nsh/native";

export type TableSortComparator<T> = (a: T, b: T) => number;
export interface UseTableSortableStateConfig<T extends Record<string, unknown>, Key extends string = string> {
  data: T[];
  sort?: TableSortState<Key>;
  defaultSort?: TableSortState<Key>;
  onSortChange?: (sort: TableSortState<Key>) => void;
  comparators?: Partial<Record<Key, TableSortComparator<T>>>;
  allowUnsortedState?: boolean;
  isMultiSortEnabled?: boolean;
}
export interface UseTableSortableStateResult<T extends Record<string, unknown>, Key extends string = string> {
  sortedData: T[];
  sort: TableSortState<Key>;
  sortConfig: UseTableSortableConfig<Key>;
  applySort: (data: T[]) => T[];
}

function missing(value: unknown): boolean {
  return value == null || (typeof value === "number" && Number.isNaN(value)) ||
    (value instanceof Date && Number.isNaN(value.getTime()));
}

function asText(value: unknown): string {
  if (value instanceof Date) return value.toISOString();
  switch (typeof value) {
    case "number": case "bigint": case "boolean": case "string": return String(value);
    default: return "";
  }
}

type CompareText = (left: string, right: string) => number;

function nativeTextOrder<T extends Record<string, unknown>>(data: T[], key: string, tag: string): CompareText {
  const strings = new Set<string>();
  for (const row of data) {
    const value = row[key];
    if (!missing(value)) strings.add(asText(value));
  }
  const values = [...strings];
  const order = tableCollationRanks(tag, values);
  if (!order) return (a, b) => a.localeCompare(b, tag, { numeric: true });
  const ranks = new Map(values.map((value, index) => [value, order[index]]));
  return (a, b) => ranks.get(a)! - ranks.get(b)!;
}

/** Retain the live configuration when a plugin is created once outside JSX. */
export function useTableSortable<T extends Record<string, unknown>, Key extends string = string>(
  config: UseTableSortableConfig<Key>,
): TableSortablePlugin {
  return {
    get sortable() {
      return nativeSortable<T, Key>({
        sort: config.sort,
        onSortChange: config.onSortChange,
        allowUnsortedState: config.allowUnsortedState,
        isMultiSortEnabled: config.isMultiSortEnabled,
      }).sortable;
    },
  };
}

export function useTableSortableState<T extends Record<string, unknown>, Key extends string = string>(
  config: UseTableSortableStateConfig<T, Key>,
): UseTableSortableStateResult<T, Key> {
  const local = signal<TableSortState<Key>>(config.defaultSort ?? []);
  const sort = () => config.sort ?? local();
  const collation = computed(() => {
    const tag = locale();
    const compare = typeof Intl.Collator === "function" ? new Intl.Collator(tag, { numeric: true }).compare : undefined;
    return { tag, compare };
  });
  function applySort(rows: T[]): T[] {
    const entries = sort();
    if (entries.length === 0) return rows;
    const { tag, compare } = collation();
    const comparators = untracked(() => config.comparators);
    const keys = entries.map(({sortKey, direction}) => {
      const custom = comparators?.[sortKey];
      let textOrder = compare;
      const compareRows = custom ?? ((a: T, b: T) => {
        const left = a[sortKey], right = b[sortKey];
        const leftMissing = missing(left), rightMissing = missing(right);
        if (leftMissing || rightMissing) return Number(leftMissing) - Number(rightMissing);
        if (typeof left === "number" && typeof right === "number") return left - right;
        textOrder ??= nativeTextOrder(rows, sortKey, tag);
        return textOrder(asText(left), asText(right));
      });
      return { compareRows, sign: direction === "descending" ? -1 : 1 };
    });
    return [...rows].sort((a, b) => {
      for (const { compareRows, sign } of keys) {
        const result = compareRows(a, b);
        if (result !== 0) return sign * result;
      }
      return 0;
    });
  }
  const sortedData = computed(() => applySort(config.data));
  return {
    get sort() { return sort(); },
    get sortedData() { return sortedData(); },
    applySort,
    sortConfig: {
      get sort() { return sort(); },
      onSortChange(next) {
        if (config.sort === undefined) local.set(next);
        else config.onSortChange?.(next);
      },
      get isMultiSortEnabled() { return config.isMultiSortEnabled; },
      get allowUnsortedState() { return config.allowUnsortedState; },
    },
  };
}
