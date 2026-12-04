import { mount, signal, Text, View } from "nsh";
import { Button, Table as NativeTable, useTableRowIndex } from "astryx-nsh";
import { Table, useBaseTablePlugins, type TableColumn, type TablePlugin } from "astryx-nsh/Table";

type Project = {id: string; owner: string};
const projects: Project[] = [{id: "Design", owner: "Ada"}];
const columns: TableColumn<Project>[] = [{key: "id", header: "Project"}, {key: "owner", header: "Owner"}];

function checkMerge() {
  const make = (): TablePlugin<Project> => ({transformColumns: cols => cols});
  const [base, settings, sort, tree, selection, pagination, a, b] = Array.from({length: 8}, make);
  const baseList = [base];
  const first = {extra: a, selection, tree, sort, secondary: b, pagination, columnSettings: settings};
  const merged = useBaseTablePlugins<Project>(baseList, first);
  const unchanged = merged.reduce((cols, plugin) => plugin.transformColumns?.(cols) ?? cols, columns);
  if (unchanged !== columns) throw Error("custom transform sequence");
  const expected = [base, settings, sort, tree, selection, pagination, a, b];
  if (merged.length !== expected.length || !expected.every((p, i) => p === merged[i])) throw Error("plugin order");
  const reordered = {pagination, extra: a, tree, columnSettings: settings, secondary: b, selection, sort};
  if (useBaseTablePlugins<Project>([base], reordered) !== merged) throw Error("lost sequence identity");
  if (useBaseTablePlugins<Project>([base], {...first, sort: make()}) === merged) throw Error("stale plugin");
  if (useBaseTablePlugins<Project>([base], {...first, extra: b, secondary: a}) === merged) throw Error("custom order");
  const duplicates = useBaseTablePlugins<Project>([a], {first: b, second: a});
  if (duplicates.length !== 3 || duplicates[0] !== duplicates[2]) throw Error("duplicate plugin");
  const native = useTableRowIndex();
  if (useBaseTablePlugins<Project>([native], {})[0] !== native) throw Error("native plugin identity");
  baseList.pop();
  if (merged[0] !== base || useBaseTablePlugins<Project>(expected, undefined) !== merged) throw Error("base mutation");
  if (useBaseTablePlugins([], undefined) !== useBaseTablePlugins([], {})) throw Error("empty sequence");
}

function App() {
  checkMerge();
  const invalid = {transformColumns: () => [], misspelled: true};
  // Simulate an untyped consumer supplying a non-callable transform.
  Object.defineProperty(invalid, "transformColumns", {value: 4, enumerable: true});
  useBaseTablePlugins<Project>([invalid]);
  const reverse = signal(false);
  const fresh = signal(false);
  const invalidEnabled = signal(false);
  const interleave = signal(false);
  const settings = { activeColumnKeys: ["id"] };
  const index = useTableRowIndex();
  const reviewer = {key: "reviewer", header: "Reviewer", renderCell: (row: Project) => <Text>{row.owner}</Text>};
  let added: TableColumn<Project>[] = [];
  const addOwner = {transformColumns(input: TableColumn<Project>[]) {
    if (input.find(col => col.key === "id") !== columns[0]) throw Error("lost caller column");
    added = [...input, reviewer];
    return added;
  }};
  const annotate = {transformColumns(input: TableColumn<Project>[]) {
    if (!input.some(col => col.key === reviewer.key)) return input;
    if ((!interleave() && input !== added) || input[input.length - 1] !== reviewer) throw Error("column transform lost its input identity");
    return input.map(col => col === reviewer ? {...col, header: interleave() ? "Indexed reviewer" : "Assigned reviewer"} : col);
  }};
  const plugins = () => interleave()
    ? {addOwner, index, annotate, columnSettings: settings}
    : fresh() && !reverse()
    ? {columnSettings: settings, index, addOwner, annotate}
    : reverse() ? {annotate, index, addOwner, columnSettings: settings}
    : {index, addOwner, columnSettings: settings, annotate};
  return <View>
    <Table label="Ordered plugins" data={projects} columns={columns} plugins={plugins()} idKey="id" />
    <NativeTable label="Native order" data={projects} columns={[{key:"id"}, {key:"owner"}]}
      plugins={invalidEnabled() ? {index, invalid, columnSettings: {activeColumnKeys: ["owner"]}} : {index, columnSettings: settings}} />
    <Button label="Insert row index between transforms" onClick={() => interleave.set(!interleave())} />
    <Text>{fresh() ? "Second record" : "First record"}</Text>
    <Button label="Recreate record" onClick={() => fresh.set(!fresh())} />
    <Button label="Check invalid plugin" onClick={() => { useBaseTablePlugins<Project>([], {invalid}); invalidEnabled.set(true); }} />
    <Button label="Reverse custom plugins" onClick={() => reverse.set(!reverse())} />
  </View>;
}
mount(App);
