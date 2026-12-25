import { effect, locale } from "nsh";
import { CheckboxInput, type TableSelectionPlugin } from "astryx-nsh/native";
import type { TablePluginAccessibility } from "./accessibility";
import type { UseTableSelectionConfig } from "./selection-state";

const SELECTION_ACCESSIBILITY: TablePluginAccessibility = Object.freeze({
  multiselectable: true,
});

/** Subscribe once per mounted row, independently of the horizontal column window. */
export function useTableSelection<T extends Record<string, unknown>>(
  config: UseTableSelectionConfig<T>,
): TableSelectionPlugin & { readonly accessibility: TablePluginAccessibility } {
  return {
    accessibility: SELECTION_ACCESSIBILITY,
    selectionHeader: label => <CheckboxInput size="sm" isLabelHidden
      label={label}
      value={config.getIsAllSelected() ? true : config.getIsIndeterminate?.() ? "indeterminate" : false}
      onChange={() => config.onSelectAll({ isAllSelected: !config.getIsAllSelected() })} />,
    bindSelectionRow: binding => {
      const item = binding.item as T;
      effect(() => {
        const label = config.getRowLabel?.(item);
        const zh = locale().startsWith("zh");
        binding.update({
          selected: config.getIsItemSelected(item),
          enabled: config.getIsItemEnabled?.(item) ?? true,
          selectable: config.getIsItemSelectable?.(item) ?? true,
          highlight: config.hasRowHighlight ?? true,
          label: label == null ? (zh ? "选择行" : "Select row") : (zh ? "选择 " : "Select ") + label,
        });
      });
      return null;
    },
    onSelectItem: change => config.onSelectItem({ item: change.item as T, isSelected: change.isSelected }),
  };
}
