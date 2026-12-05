import {mount, signal, Text, View} from "nsh";
import {Button, Table as RootTable, useTableRowIndex as nativeIndex} from "astryx-nsh";
import {Table, useTableRowIndex, useTableRowsVirtualization} from "astryx-nsh/Table";

type Project = {id: string};
const a = Object.freeze({id: "Alpha"});
const b = Object.freeze({id: "Beta"});
const c = Object.freeze({id: "Gamma"});
const column = {key: "id", header: "Project", metadata: Symbol("source")};
const columns = [column];
Object.freeze(columns);
const rows = [a, b, c];

function App() {
  const direct = useTableRowIndex<Project>({startFrom: 40, label: "Ordinal"});
  const {transformColumns, transformBodyCell} = direct;
  const first = transformColumns(columns);
  const second = transformColumns(columns);
  const [indexColumn, original] = first;
  if (nativeIndex().rowModel !== "flat" || direct.rowModel !== "flat" ||
      first === second || indexColumn !== second[0] || original !== column ||
      original.metadata !== column.metadata || indexColumn.header !== "Ordinal" ||
      indexColumn.align !== "end" || indexColumn.resizable !== false ||
      indexColumn.width?.value !== 48 || columns.length !== 1) throw Error("column contract");
  const props = Object.freeze({children: "unchanged"});
  transformBodyCell(props, column, a, 0, first, {logicalIndex: 91});
  transformBodyCell(props, indexColumn, a, 0, first);
  if (indexColumn.renderCell(a) !== null) throw Error("recorded unrelated cell");
  if (transformBodyCell(props, indexColumn, a, 0, first, {logicalIndex: 3}) !== props) throw Error("replaced props");

  let reads = 0;
  const ref = useTableRowIndex<Project>({data: [a, b, a], getRowKey(row) { reads++; return row.id; }});
  const [refColumn] = ref.transformColumns([]);
  if (reads !== 0) throw Error("eager key lookup");
  const duplicate = refColumn.renderCell({id: "Alpha"});
  if (Number(reads) !== 4 || refColumn.renderCell(c) !== null || Number(reads) !== 5) throw Error("reference index cache");

  const source = useTableRowIndex<Project>();
  const [mountedColumn] = source.transformColumns(columns);
  const reversed = signal(false);
  const native = nativeIndex();
  const captured = signal(0);
  const ordered = () => reversed() ? [c, b, a] : rows;
  const inspect = {transformColumns<C extends {key: string}>(input: C[]): C[] {
    if (!Object.is(input[0], mountedColumn) || !Object.is(input[1], column)) throw Error("installed plugin lost the original columns");
    return input;
  }};
  const many = Array.from({length: 160}, (_, i) => ({id: "Entry " + i}));
  let windowReads = 0;
  const windowed = useTableRowIndex({data: many, getRowKey: row => { windowReads++; return row.id; }});
  const [windowColumn] = windowed.transformColumns(columns);
  const checkWindow = {transformColumns<C extends {key: string}>(input: C[]) {
    if (!Object.is(input[0], windowColumn)) throw Error("lost windowed column");
    return input;
  }};
  const viewport = useTableRowsVirtualization({rowHeight: 44, initialViewportHeight: 140});
  return <View>
    <Button label="Reorder projects" onClick={() => reversed.set(!reversed())} />
    <Button label="Read mounted ordinal" onClick={() => {
      if (windowReads) throw Error("windowed table consulted reference keys");
      captured.set(captured() + 1);
    }} />
    {captured() > 0 && <View role="group" accessibilityLabel="Mounted number">{mountedColumn.renderCell(a)}<Text>{"Read " + captured()}</Text></View>}
    <Text>Direct ordinal</Text>{indexColumn.renderCell(a)}
    <View role="group" accessibilityLabel="Duplicate reference"><Text>Last matching key</Text>{duplicate}</View>
    <Table label="Precomputed columns" data={[a, b]} columns={ref.transformColumns(columns)} />
    <RootTable label="Root factory" data={ordered()} columns={columns} plugins={{native}} idKey="id" />
    <RootTable label="Native ordinal" data={ordered()} columns={columns} plugins={{source, inspect}} idKey="id" />
    <Table label="Installed ordinal" data={ordered()} columns={columns} plugins={{source, inspect}} idKey="id" />
    <View style={{height: 140}}>
      <Table label="Windowed ordinal" data={many} columns={columns} idKey="id" plugins={{windowed, checkWindow}} virtualization={viewport} />
    </View>
  </View>;
}
mount(App);
