import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, pixel, useTableInfiniteScroll, useTableRowsVirtualization } from "astryx-nsh/Table";

function App() {
  const rows = signal<{ id: string }[]>([]);
  const requests = signal(0);
  const loading = signal(false);
  const more = signal(true);
  const windowed = signal(false);
  const geometry = useTableRowsVirtualization({ rowHeight: 44, initialViewportHeight: 176 });
  let lastBatch = false;
  let settle: ((success: boolean) => void) | undefined;
  const plugin = useTableInfiniteScroll({
    get hasMore() { return more(); },
    get isLoading() { return loading(); },
    onLoadMore() {
      requests.set(requests() + 1);
      if (lastBatch) return Promise.resolve().then(() => {
        rows.set([...rows(), { id: "Final batch" }]);
        more.set(false);
      });
      return new Promise<void>((resolve, reject) => {
        settle = success => {
          settle = undefined;
          if (!success) { reject(new Error("Batch unavailable")); return; }
          const id = "Batch " + requests();
          rows.set([...rows(), { id }]);
          resolve();
        };
      });
    },
  });
  return <View style={{ width: 360 }}>
    <Text>{"Requests " + requests()}</Text>
    <Button label="Resolve batch" onClick={() => settle?.(true)} />
    <Button label="Reject batch" onClick={() => settle?.(false)} />
    <Button label="Toggle external loading" onClick={() => loading.set(!loading())} />
    <Button label="Make next batch the last" onClick={() => { lastBatch = true; }} />
    <Button label="Finish" onClick={() => more.set(false)} />
    <Button label="Show history" onClick={() => {
      rows.set(Array.from({ length: 60 }, (_, i) => ({ id: "History " + (i + 1) })));
      windowed.set(true);
    }} />
    <View style={windowed() ? { height: 176 } : {}}>
      <Table label="Batches" virtualization={windowed() ? geometry : undefined} data={rows()} idKey="id" plugins={{ incremental: plugin }}
        columns={[{ key: "id", header: "Batch", width: pixel(720) }]} />
    </View>
  </View>;
}

mount(App);
