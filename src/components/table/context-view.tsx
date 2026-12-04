import {
  TableContext as Consumer, TableContextProvider as Provider,
  type TableContextProps, type TableContextProviderProps, type TableContextValue,
} from "astryx-nsh/native";

type ProviderProps = TableContextProviderProps & { value: TableContextValue | null };

/** Provide a whole appearance or read it with a function child. */
function Context(props: TableContextProps | ProviderProps) {
  if ("value" in props) return <Provider {...props} />;
  return <Consumer {...props} />;
}

export const TableContext = Object.assign(Context, { Provider, Consumer });
