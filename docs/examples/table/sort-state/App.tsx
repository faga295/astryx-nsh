import { mount, View } from "nsh";
import { setLocale } from "nsh/i18n";
import { Button } from "astryx-nsh";
import { Table, useTableSortable, useTableSortableState } from "astryx-nsh/Table";

const files = [
  { id: 1, name: "z", size: 10 },
  { id: 2, name: "file10", size: 4 },
  { id: 3, name: "ä", size: 10 },
  { id: 4, name: "file2", size: 4 },
];

function App() {
  const state = useTableSortableState<typeof files[number], "name" | "size">({
    data: files, defaultSort: [{ sortKey: "name", direction: "ascending" }], isMultiSortEnabled: true,
  });
  const sort = useTableSortable(state.sortConfig);
  return <View>
    <View style={{ flexDirection: "row" }}>
      <Button label="Svenska" onClick={() => setLocale("sv-SE")} />
      <Button label="Deutsch" onClick={() => setLocale("de-DE")} />
    </View>
    <Table label="Files" idKey="id" data={state.sortedData} plugins={{ sort }}
      columns={[{ key: "name", header: "Name", sortable: true }, { key: "size", header: "Size", sortable: true }]} />
  </View>;
}
mount(App);
