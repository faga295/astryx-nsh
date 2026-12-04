import { TableRowStatusMarker, type TableRowStatusPlugin } from "astryx-nsh/native";

export type TableRowStatusColor = "accent" | "success" | "error" | "warning" | "red" |
  "orange" | "green" | "yellow" | "blue" | "gray";
export interface TableRowStatus {
  color: TableRowStatusColor | (string & {});
  icon?: string;
  label: string;
}
export interface TableSemanticRowStatus {
  status: "success" | "warning" | "error";
  color?: never;
  icon?: never;
  label: string;
}
export interface UseTableRowStatusConfig<T extends Record<string, unknown>> {
  getStatus: (item: T) => (TableRowStatus & { status?: never }) | TableSemanticRowStatus | null;
}

export function useTableRowStatus<T extends Record<string, unknown>>(config: UseTableRowStatusConfig<T>): TableRowStatusPlugin {
  return { rowStatus: item => <TableRowStatusMarker value={config.getStatus(item as T)} /> };
}
