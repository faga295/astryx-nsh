import { effect, type JSX } from "nsh";
import type { TableRowExpansionPlugin } from "astryx-nsh/native";

export interface UseTableRowExpansionConfig<T extends Record<string, unknown>> {
  expandedKeys: Set<string>;
  onToggle: (key: string) => void;
  getRowKey: (item: T) => string;
  renderExpanded: (item: T) => JSX.Element;
  getRowLabel?: (item: T) => string;
  getIsItemExpandable?: (item: T) => boolean;
  panelVariant?: "muted" | "transparent";
  hasRowClickExpansion?: boolean;
  animatedLayout?: boolean;
}

export function useTableRowExpansion<T extends Record<string, unknown>>(
  config: UseTableRowExpansionConfig<T>,
): TableRowExpansionPlugin & { readonly rowModel: "detail" } {
  return {
    rowModel: "detail",
    bindDetailRow: binding => {
      const item = binding.item as T;
      effect(() => {
        const expandable = config.getIsItemExpandable?.(item) ?? true;
        binding.update({
          expandable,
          open: expandable && config.expandedKeys.has(config.getRowKey(item)),
          label: expandable ? config.getRowLabel?.(item)?.trim() ?? "" : "",
          clickRow: expandable && (config.hasRowClickExpansion ?? false),
          muted: config.panelVariant === "muted",
        });
      });
      return null;
    },
    onToggleDetail: item => config.onToggle(config.getRowKey(item as T)),
    renderExpanded: item => config.renderExpanded(item as T),
  };
}
