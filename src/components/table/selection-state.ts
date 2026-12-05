import { computed } from "nsh";

export interface UseTableSelectionStateConfig<T extends Record<string, unknown>> {
  data: T[];
  idKey: (keyof T & string) | ((item: T) => string);
  getIsItemSelectable?: (item: T) => boolean;
  getIsItemEnabled?: (item: T) => boolean;
  selectedKeys: Set<string>;
  setSelectedKeys: (next: Set<string> | ((previous: Set<string>) => Set<string>)) => void;
}

export interface UseTableSelectionConfig<T extends Record<string, unknown>> {
  getIsItemSelected: (item: T) => boolean;
  onSelectItem: (change: { item: T; isSelected: boolean }) => void;
  onSelectAll: (change: { isAllSelected: boolean }) => void;
  getIsAllSelected: () => boolean;
  getIsIndeterminate?: () => boolean;
  getIsItemSelectable?: (item: T) => boolean;
  getIsItemEnabled?: (item: T) => boolean;
  getRowLabel?: (item: T) => string;
  hasRowHighlight?: boolean;
}

export interface TableSelectionState {
  readonly selectedKeys: ReadonlySet<string>;
  readonly selectedCount: number;
  readonly hasSelection: boolean;
  clearSelection: () => void;
}

export interface UseTableSelectionStateResult<T extends Record<string, unknown>> {
  selectionConfig: UseTableSelectionConfig<T>;
  selectionState: TableSelectionState;
}

/** Manage selection over the visible records while preserving keys from other pages. */
export function useTableSelectionState<T extends Record<string, unknown>>(
  config: UseTableSelectionStateConfig<T>,
): UseTableSelectionStateResult<T> {
  const id = (item: T) => {
    const key = config.idKey;
    return typeof key === "function" ? key(item) : String(item[key]);
  };
  const selectable = (item: T) => config.getIsItemSelectable?.(item) ?? true;
  const enabled = (item: T) => config.getIsItemEnabled?.(item) ?? true;
  const actionable = computed(() => config.data.filter(item => selectable(item) && enabled(item)).map(id));
  const eligible = computed(() => new Set(actionable()));
  const selected = computed(() => actionable().filter(key => config.selectedKeys.has(key)).length);
  const clearSelection = () => config.setSelectedKeys(new Set());
  const selectionState = computed((): TableSelectionState => {
    const keys = config.selectedKeys;
    return { selectedKeys: keys, selectedCount: keys.size, hasSelection: keys.size > 0, clearSelection };
  });
  return {
    selectionConfig: {
      getIsItemSelectable: selectable,
      getIsItemEnabled: enabled,
      getIsItemSelected: item => config.selectedKeys.has(id(item)),
      getIsAllSelected: () => eligible().size > 0 && [...eligible()].every(key => config.selectedKeys.has(key)),
      getIsIndeterminate: () => selected() > 0 && selected() < eligible().size,
      onSelectItem: ({ item, isSelected }) => config.setSelectedKeys(previous => {
        const next = new Set(previous);
        if (isSelected) next.add(id(item));
        else next.delete(id(item));
        return next;
      }),
      onSelectAll: ({ isAllSelected }) => {
        const next = new Set(config.selectedKeys);
        for (const key of eligible()) {
          if (isAllSelected) next.add(key);
          else next.delete(key);
        }
        config.setSelectedKeys(next);
      },
    },
    get selectionState() { return selectionState(); },
  };
}
