import {mount, signal, Text, View} from "nsh";
import {Button, Table as NativeTable, useTableColumnSettings as fromRoot} from "astryx-nsh";
import {Table, useTableColumnSettings, useTableColumnSettingsState} from "astryx-nsh/Table";

type Project = {id: string; owner: string};
type Key = keyof Project;
const columns = [
  {key: "id", header: "Project", metadata: {name: "identifier"}},
  {key: "owner", header: "Owner", metadata: {name: "person"}, renderCell: (row: Project) => <Text>{row.owner}</Text>},
];
const projects: Project[] = [{id:"Design", owner:"Ada"}];

function App() {
  const keys = signal<readonly Key[]>(["owner", "id"]);
  const settings = useTableColumnSettingsState<Key>({
    columns: [{key:"id",label:"Project"}, {key:"owner",label:"Owner"}],
    get activeColumnKeys() { return keys(); },
    onChangeActiveColumnKeys: keys.set,
  });
  const config = settings.columnSettingsConfig;
  const plugin = useTableColumnSettings<Project, Key>(config);
  const {transformColumns} = plugin;
  for (const activeColumnKeys of [[], ["unknown"]]) {
    const empty = fromRoot({columns: [], activeColumnKeys, onChangeActiveColumnKeys() {}});
    if (empty.transformColumns(columns).length) throw Error("unmatched column");
  }
  function inspect() {
    const first = columns[0];
    const secondOwner = {...columns[1], header:"Second owner"};
    const source = Object.freeze([first, columns[1], secondOwner]);
    const projected = transformColumns(source);
    const expected = keys().includes("owner") ? [columns[1], secondOwner, first] : [first];
    if (projected === source || !expected.every((col, i) => col === projected[i]) ||
        projected.length !== expected.length || source[0] !== first ||
        projected[0].metadata !== expected[0].metadata) throw Error("column identity or stable order");
    return "Direct columns " + projected.map(col => col.header).join(", ");
  }
  const root = fromRoot<Project, Key>(config);
  const showRoot = signal(true);
  const useFixed = signal(false);
  const fixed = fromRoot<Project, Key>({...config, activeColumnKeys:["owner"]});
  const override = signal(false);
  const customPlugins = {columnSettings:{...root, transformColumns<C extends {key:string}>(input: C[]) {
    return input.filter(col => col.key === "owner").map(col => ({...col, header:"Custom owner"}));
  }}};
  const rootPlugins = {columnSettings:root};
  const fixedPlugins = {columnSettings:fixed};
  return <View>
    <Text>{fromRoot === useTableColumnSettings ? "Shared column settings" : "Different column settings"}</Text>
    <Text>{inspect()}</Text>
    <Table label="Column settings" columns={columns} data={projects} plugins={override() ? customPlugins : {columnSettings:plugin}} />
    {showRoot() && <NativeTable label="Root column settings" columns={[{key:"id",header:"Project"},{key:"owner",header:"Owner"}]}
      data={projects} plugins={override() ? customPlugins : useFixed() ? fixedPlugins : rootPlugins} />}
    <Button label="Reapply same keys" onClick={() => keys.set([...keys()])} />
    <Button label="Mount root table" onClick={() => showRoot.set(!showRoot())} />
    <Button label="Override transform" onClick={() => override.set(!override())} />
    <Button label="Swap root plugin" onClick={() => useFixed.set(!useFixed())} />
    <Button label="Change columns" onClick={() => keys.set(keys().includes("owner") ? ["id"] : ["id","owner","id"])} />
  </View>;
}
mount(App);
