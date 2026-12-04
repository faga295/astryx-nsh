import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, useTableInfiniteScroll, useTableRowExpansion, useTableRowsVirtualization } from "astryx-nsh/Table";

const rows = Array.from({ length: 24 }, (_, i) => ({ id: i, name: "Project " + i }));
function App() {
  const flat = signal(false);
  const calls = signal(0);
  const more = signal(true);
  const detail = useTableRowExpansion<typeof rows[number]>({
    expandedKeys: new Set(["project/23"]),
    getRowKey: row => "project/" + row.id,
    onToggle: () => {},
    renderExpanded: row => <Text>{"Details of " + row.name}</Text>,
  });
  const loading = useTableInfiniteScroll({
    get hasMore() { return more(); },
    isLoading: false,
    async onLoadMore() { calls.set(calls() + 1); more.set(false); },
  });
  const window = useTableRowsVirtualization({ rowHeight: 44, initialViewportHeight: 132 });
  return <View>
    <Text>{"Requests " + calls()}</Text>
    <Button label="Use flat rows" onClick={() => flat.set(true)} />
    <View style={{height: 132}}>
      <Table label="Windowed projects" data={rows} idKey="id" columns={[{key: "name"}]}
        virtualization={window} plugins={flat() ? { loading } : { detail, loading }} />
    </View>
  </View>;
}
mount(App);
