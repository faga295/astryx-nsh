import {mount, signal, View} from "nsh";
import {Button, Table, useTableRowIndex} from "astryx-nsh";
import * as root from "astryx-nsh";
import * as table from "astryx-nsh/Table";

const names = [
  "Table", "useTableColumnsVirtualization", "useTableRowsVirtualization", "TableRow",
  "TableCell", "TableHeaderCell", "TableHeader", "TableBody",
  "TableFooter", "TableContext", "TableSelectionToolbar", "useTableSelection",
  "useTableSelectionState", "useTableSortable", "useTableSortableState", "useTablePagination",
  "paginateData", "useTableColumnSettings", "useTableColumnSettingsState", "useTableColumnResize",
  "useTableStickyColumns", "useTableGroupedRows", "useTableRowIndex", "useTableInfiniteScroll",
  "useTableRowStatus", "useTableRowExpansion", "useTableTreeData", "useTableTreeState",
  "resolveContextActions", "useTableFiltering", "useTableFilterState", "toSearchFilters",
  "useBaseTablePlugins", "proportional", "pixel", "generateColumns",
  "resolveColumnWidths", "DEFAULT_MIN_COLUMN_WIDTH",
] as const;
for (const name of names) {
  if (root[name] === undefined || table[name] === undefined) throw Error("Missing " + name);
}

function App() {
  const rows = [Object.freeze({id: "Alpha"}), Object.freeze({id: "Beta"})];
  const column = Object.freeze({key: "id", header: "Project"});
  const columns = Object.freeze([column]);
  const direct = useTableRowIndex({startFrom: 10});
  const transformed = direct.transformColumns(columns);
  const [index, original] = transformed;
  if (useTableRowIndex !== table.useTableRowIndex || original !== column ||
      direct.transformColumns(columns)[0] !== index || index.renderCell(rows[0]) !== null)
    throw Error("Row index column identity");
  const props = Object.freeze({});
  if (direct.transformBodyCell(props, index, rows[0], 0, transformed, {logicalIndex: 3}) !== props)
    throw Error("Cell properties changed");
  const reverse = signal(false);
  return <View>
    {index.renderCell(rows[0])}
    <Button label="Reverse projects" onClick={() => reverse.set(!reverse())} />
    <Table label="Package projects" data={reverse() ? [...rows].reverse() : rows}
      columns={[column]} plugins={{ordinal: useTableRowIndex()}} idKey="id" />
  </View>;
}
mount(App);
