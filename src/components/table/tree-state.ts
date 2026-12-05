import { computed, signal } from "nsh";

export interface TableTreeRowMeta {
  id: string;
  level: number;
  hasChildren: boolean;
  isExpanded: boolean;
}
export interface UseTableTreeDataConfig<T extends Record<string, unknown>> {
  getRowMeta: (item: T) => TableTreeRowMeta | undefined;
  onToggleItem: (item: T) => void;
  getRowLabel?: (item: T) => string;
  hasExpandableRows: boolean;
  isAllExpanded?: boolean | "indeterminate";
  onExpandAll?: () => void;
  onCollapseAll?: () => void;
  hasExpandAllControl?: boolean;
  indent?: "sm" | "md" | "lg";
  treeColumnKey?: string;
  hasRowClickExpansion?: boolean;
}
export interface UseTableTreeStateConfig<T extends Record<string, unknown>> {
  data: T[];
  idKey: (keyof T & string) | ((item: T) => string | number);
  childrenKey?: string;
  defaultExpandedIds?: Iterable<string>;
  expandedIds?: ReadonlySet<string>;
  onExpandedIdsChange?: (ids: ReadonlySet<string>) => void;
  isItemExpandable?: (item: T) => boolean;
  sortSiblings?: (siblings: T[]) => T[];
  indent?: "sm" | "md" | "lg";
  treeColumnKey?: string;
}
export interface UseTableTreeStateResult<T extends Record<string, unknown>> {
  visibleData: T[];
  treeConfig: UseTableTreeDataConfig<T>;
  expandedIds: ReadonlySet<string>;
  isAllExpanded: boolean | "indeterminate";
  expandAll: () => void;
  collapseAll: () => void;
}

export function useTableTreeState<T extends Record<string, unknown>>(
  config: UseTableTreeStateConfig<T>,
): UseTableTreeStateResult<T> {
  const local = signal<ReadonlySet<string>>(new Set(config.defaultExpandedIds));
  const expanded = () => config.expandedIds ?? local();
  const idOf = (item: T) => String(typeof config.idKey === "function" ? config.idKey(item) : item[config.idKey]);
  const children = (item: T): T[] => {
    const rows = item[config.childrenKey ?? "children"];
    return Array.isArray(rows) ? rows : [];
  };
  const expandable = (item: T) => config.isItemExpandable?.(item) ?? children(item).length > 0;

  // Track the current path only. A repeated id on a different branch is not a cycle.
  function walk(sort: ((rows: T[]) => T[]) | undefined, visit: (item: T, id: string, level: number) => boolean) {
    const siblings = (items: T[]) => sort ? sort([...items]) : items;
    const stack = [{ rows: siblings(config.data), index: 0, parent: null as string | null }];
    const path = new Set<string>();
    while (stack.length) {
      const frame = stack[stack.length - 1];
      if (frame.index >= frame.rows.length) {
        stack.pop();
        if (frame.parent !== null) path.delete(frame.parent);
        continue;
      }
      const item = frame.rows[frame.index++];
      const id = idOf(item);
      if (path.has(id) || !visit(item, id, stack.length - 1)) continue;
      const branch = children(item);
      if (branch.length) {
        path.add(id);
        stack.push({ rows: siblings(branch), index: 0, parent: id });
      }
    }
  }
  const visible = computed(() => {
    const rows: T[] = [];
    const meta = new Map<string, TableTreeRowMeta>();
    const ids = expanded();
    walk(config.sortSiblings, (item, id, level) => {
      const hasChildren = expandable(item);
      const isExpanded = hasChildren && ids.has(id);
      rows.push(item);
      meta.set(id, { id, level, hasChildren, isExpanded });
      return isExpanded;
    });
    return { rows, meta };
  });
  const parents = computed(() => {
    const ids: string[] = [];
    walk(undefined, (item, id) => {
      if (expandable(item)) ids.push(id);
      return true;
    });
    return ids;
  });
  const all = computed(() => {
    const ids = parents();
    const selected = expanded();
    const count = ids.filter(id => selected.has(id)).length;
    return count === 0 ? false : count === ids.length ? true : "indeterminate" as const;
  });

  // Two controlled operations in one event must compose before the owner publishes its set.
  let draft: { base: ReadonlySet<string>; next: ReadonlySet<string> } | undefined;
  function commit(next: Set<string>) {
    if (config.expandedIds === undefined) local.set(next);
    else {
      const request = {base: config.expandedIds, next};
      draft = request;
      Promise.resolve().then(() => { if (draft === request) draft = undefined; });
    }
    config.onExpandedIdsChange?.(next);
  }
  const expandAll = () => commit(new Set(parents()));
  const collapseAll = () => commit(new Set());
  return {
    get visibleData() { return visible().rows; },
    get expandedIds() { return expanded(); },
    get isAllExpanded() { return all(); },
    expandAll, collapseAll,
    treeConfig: {
      getRowMeta: item => visible().meta.get(idOf(item)),
      onToggleItem(item) {
        const base = expanded();
        const next = new Set(draft?.base === base ? draft.next : base);
        const id = idOf(item);
        if (next.has(id)) next.delete(id);
        else next.add(id);
        commit(next);
      },
      get hasExpandableRows() { return parents().length > 0; },
      get isAllExpanded() { return all(); },
      onExpandAll: expandAll,
      onCollapseAll: collapseAll,
      get indent() { return config.indent; },
      get treeColumnKey() { return config.treeColumnKey; },
    },
  };
}
