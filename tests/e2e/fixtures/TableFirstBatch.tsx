import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, useTableInfiniteScroll, useTableRowsVirtualization } from "astryx-nsh/Table";

function FirstBatch() {
  const data = signal<{ id: string }[]>([]);
  const blocked = signal(true);
  const virtual = useTableRowsVirtualization({ rowHeight: 44, initialViewportHeight: 132 });
  const load = useTableInfiniteScroll({
    get hasMore() { return data().length < 3; },
    get isLoading() { return blocked(); },
    async onLoadMore() {
      const ids = ["First row", "Second row", "Third row"];
      data.set([...data(), { id: ids[data().length] }]);
    },
  });
  return <View style={{ height: 360 }}>
    <Button label="Enable loading" onClick={() => blocked.set(false)} />
    <Table label="Windowed" data={data()} idKey="id" columns={[{ key: "id" }]} virtualization={virtual}
      emptyState={<Text>Waiting for rows</Text>} plugins={{ load }} />
  </View>;
}

mount(FirstBatch);
