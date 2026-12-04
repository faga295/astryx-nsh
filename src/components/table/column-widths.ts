// The public result keeps insertion order, even for integer-like column keys.
import type { JSX } from "nsh";
import { DEFAULT_MIN_COLUMN_WIDTH, type TableColumn as NativeTableColumn } from "astryx-nsh/native";

import type { TableFilterFieldRef } from "./filter-state";

export type TableColumn<T extends Record<string, unknown> = Record<string, unknown>> =
  Omit<NativeTableColumn, "renderCell"> & { filter?: string | TableFilterFieldRef; renderCell?: ((row: T) => JSX.Element) | null };

export interface ResolvedColumnWidth {
  style: { width?: string; minWidth: string };
}
export interface ResolvedColumnWidths {
  columns: Map<string, ResolvedColumnWidth>;
  tableMinWidth: number;
}

export function resolveColumnWidths<T extends Record<string, unknown>>(
  columns: ReadonlyArray<TableColumn<T>>,
): ResolvedColumnWidths {
  let fixed = 0;
  let units = 0;
  for (const { width } of columns) {
    if (width?.type === "pixel") fixed += width.value;
    else units += width?.value ?? 1;
  }

  let flexible = 0;
  const resolved = new Map<string, ResolvedColumnWidth>();
  for (const { key, width } of columns) {
    if (width?.type === "pixel") {
      const length = `${width.value}px`;
      resolved.set(key, { style: { width: length, minWidth: length } });
    } else {
      const floor = width?.minWidth ?? (width == null ? 60 : DEFAULT_MIN_COLUMN_WIDTH);
      const weight = width?.value ?? 1;
      const style: ResolvedColumnWidth["style"] = { minWidth: `${floor}px` };
      if (units > 0) {
        style.width = `${(weight / units) * 100}%`;
        const required = (floor * units) / weight;
        if (required > flexible) flexible = required;
      }
      resolved.set(key, { style });
    }
  }
  return { columns: resolved, tableMinWidth: fixed + flexible };
}
