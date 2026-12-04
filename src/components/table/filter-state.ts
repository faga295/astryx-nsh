import { signal } from "nsh";
import type { PowerSearchConfig, TableFilterFieldRef, TableFilterState, TableFilterValue } from "astryx-nsh/native";
export { toSearchFilters, type TableFilterFieldRef, type TableFilterState, type TableFilterValue } from "astryx-nsh/native";

export interface UseTableFilterStateResult {
  filters: TableFilterState;
  onFilterChange: (key: string, value: TableFilterValue | null) => void;
  clearAll: () => void;
}

export function useTableFilterState(initialState: TableFilterState = {}): UseTableFilterStateResult {
  const filters = signal(initialState);
  return {
    get filters() { return filters(); },
    onFilterChange(key, value) {
      filters.update(previous => {
        const next = { ...previous, [key]: value ?? undefined };
        if (value == null) delete next[key];
        return next;
      });
    },
    clearAll: () => filters.set({}),
  };
}

export function resolveFilterOperator(filter: string | TableFilterFieldRef, searchConfig: PowerSearchConfig) {
  const fieldKey = typeof filter === "string" ? filter : filter.field;
  const field = searchConfig.fields.find(field => field.key === fieldKey);
  if (!field) return;
  const requested = (typeof filter === "object" && filter.operator) || field.defaultOperator;
  const operator = requested ? field.operators.find(op => op.key === requested) : field.operators[0];
  if (operator) return { fieldKey, operator };
}
