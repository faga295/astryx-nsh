import { effect } from "nsh";
import type { TableTreeDataPlugin } from "astryx-nsh/native";
import type { UseTableTreeDataConfig } from "./tree-state";

/** Add hierarchical disclosures to the visible preorder, preserving the table's original cells. */
export function useTableTreeData<T extends Record<string, unknown>>(config: UseTableTreeDataConfig<T>): TableTreeDataPlugin {
  return {
    bindTreeData(binding) {
      const items = binding.items as T[];
      effect(() => {
        const active = config.hasExpandableRows;
        const all = config.isAllExpanded;
        binding.update({
          hasExpandableRows: active,
          treeColumnKey: config.treeColumnKey,
          indent: { sm: 12, md: 16, lg: 24 }[config.indent ?? "md"],
          clickRows: config.hasRowClickExpansion ?? false,
          headerExpanded: active && config.hasExpandAllControl && all !== undefined && config.onExpandAll && config.onCollapseAll
            ? all === true : null,
          rows: active ? items.map(item => {
            const meta = config.getRowMeta(item);
            return meta ? {
              id: meta.id, level: meta.level, hasChildren: meta.hasChildren, isExpanded: meta.isExpanded,
              label: meta.hasChildren ? config.getRowLabel?.(item) : undefined,
            } : null;
          }) : [],
        });
      });
      return null;
    },
    onToggleTreeRow(request) {
      const item = request.item as T;
      const meta = config.getRowMeta(item);
      if (meta?.hasChildren && meta.isExpanded !== request.expanded) config.onToggleItem(item);
    },
    onToggleTreeAll: expand => expand ? config.onExpandAll?.() : config.onCollapseAll?.(),
  };
}
