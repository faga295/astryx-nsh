import { mount, signal, Text, View } from "nsh";
import { Button, Table, useTableColumnSettings, useTableColumnSettingsState, type UseTableColumnSettingsStateConfig } from "astryx-nsh";
import { useTableColumnSettingsState as fromSubpath } from "astryx-nsh/Table";

const columns = [
  { key: "id", label: "Project" },
  { key: "owner", label: "Owner" },
  { key: "id", label: "Project again", isAlwaysVisible: true },
  { key: "team", label: "Team", isAlwaysVisible: true },
];

function checkOperations() {
  const initial = Object.freeze(["owner", "id", "owner"]);
  const calls: string[][] = [];
  const config: UseTableColumnSettingsStateConfig = {
    columns, activeColumnKeys: initial,
    onChangeActiveColumnKeys(next) {
      if (this !== config || next === config.activeColumnKeys || next === config.defaultColumnKeys) {
        throw Error("lost controlled callback receiver or reused its input");
      }
      calls.push([...next]);
    },
  };
  const state = useTableColumnSettingsState(config);
  if (fromSubpath !== useTableColumnSettingsState || state.columnSettingsConfig !== config ||
      state.activeColumnKeys !== initial) throw Error("column settings state identity");
  const { toggleColumn, isColumnActive, isColumnToggleable, showAllColumns, resetToDefault, setActiveColumnKeys } = state;
  if (!isColumnActive("owner") || isColumnActive("team") || isColumnToggleable("id") || !isColumnToggleable("other")) {
    throw Error("column visibility queries");
  }
  toggleColumn("id");
  toggleColumn("owner");
  toggleColumn("other");
  showAllColumns();
  resetToDefault();
  config.defaultColumnKeys = [];
  resetToDefault();
  config.defaultColumnKeys = ["owner", "owner"];
  resetToDefault();
  setActiveColumnKeys(["team", "other", "team"]);
  config.columns = [{key: "free", label: "Free", get isAlwaysVisible(): boolean { throw Error("unrelated visibility read"); }}];
  showAllColumns();
  config.columns = [];
  showAllColumns();
  setActiveColumnKeys([]);
  const all = ["id", "owner", "id", "team"];
  const expected = [["id"], [...initial, "other"], all, all, [], ["owner", "owner"], ["team", "other", "id"], ["free"], [], []];
  if (JSON.stringify(calls) !== JSON.stringify(expected) || state.activeColumnKeys !== initial) {
    throw Error("unexpected controlled changes " + JSON.stringify(calls));
  }
}

function App() {
  checkOperations();
  type Key = "id" | "owner";
  const keys = signal<readonly Key[]>(["id", "owner"]);
  const lock = signal(false);
  const alternate = signal(false);
  const callback = signal("initial");
  const config: UseTableColumnSettingsStateConfig<Key> = {
    get columns() { return [{key: "id", label: "Project", isAlwaysVisible: true}, {key: "owner", label: "Owner", isAlwaysVisible: lock()}] as const; },
    get activeColumnKeys() { return keys(); },
    get onChangeActiveColumnKeys() {
      const label = alternate() ? "replacement" : "initial";
      return (next: readonly Key[]) => { callback.set(label); keys.set(next); };
    },
  };
  const state = fromSubpath(config);
  const { toggleColumn, setActiveColumnKeys } = state;
  const plugin = useTableColumnSettings(state.columnSettingsConfig);
  return <View>
    <Text>{state.activeColumnKeys === keys() && state.isColumnActive("owner") === keys().includes("owner")
      ? "Active " + state.activeColumnKeys.join(",") : "Stale keys"}</Text>
    <Text>{state.isColumnToggleable("owner") ? "Owner optional" : "Owner required"}</Text>
    <Text>{"Callback " + callback()}</Text>
    <Table label="Controlled columns" columns={[{key:"id", header:"Project"}, {key:"owner", header:"Owner"}]}
      data={[{id:"Design", owner:"Ada"}]} plugins={{columnSettings:plugin}} />
    <Button label="Toggle owner" onClick={() => toggleColumn("owner")} />
    <Button label="Change config" onClick={() => { alternate.set(true); lock.set(true); keys.set(["owner"]); }} />
    <Button label="Apply empty selection" onClick={() => setActiveColumnKeys([])} />
  </View>;
}
mount(App);
