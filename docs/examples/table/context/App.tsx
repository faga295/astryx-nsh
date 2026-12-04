import { mount, signal, Text, View } from "nsh";
import { Button, Dialog, Popover, Table as NativeTable } from "astryx-nsh";
import {
  Table, TableBody, TableCell, TableContext, TableRow,
  useTableRowsVirtualization, type TableContextValue,
} from "astryx-nsh/Table";

function ReadAppearance(props: { name: string }) {
  return <TableContext.Consumer>{value => <Text>{props.name + ": " + (value
    ? [value.density, value.dividers, value.isStriped, value.hasHover, value.verticalAlign, value.textOverflow].join(" / ")
    : "none")}</Text>}</TableContext.Consumer>;
}

function Counter() {
  const count = signal(0);
  return <Button label={"Count " + count()} onClick={() => count.update(n => n + 1)} />;
}

function App() {
  const spacious = signal(false);
  const dialog = signal(false);
  const popover = signal(false);
  const custom: TableContextValue = {
    density: "compact", dividers: "none", isStriped: false, hasHover: true,
    verticalAlign: "bottom", textOverflow: "truncate",
  };
  const rows = useTableRowsVirtualization({ rowHeight: 44, initialViewportHeight: 180 });
  return <View>
    <Button label="Change density" onClick={() => spacious.update(previous => !previous)} />
    <ReadAppearance name="Outside" />
    <TableContext.Provider value={spacious() ? null : custom}>
      <ReadAppearance name="Provided" />
      <TableContext value={null}><ReadAppearance name="Cleared" /></TableContext>
    </TableContext.Provider>
    <TableContext.Provider value={{ ...custom, density: spacious() ? "spacious" : "compact" }}>
      <TableContext.Consumer>{value => <View><Text>{"Counter density: " + value?.density}</Text><Counter /></View>}</TableContext.Consumer>
      <TableContext.Consumer>{value => {
        const { density } = value!;
        return <Text>{"Snapshot: " + density + " / " + Object.keys(value!).length}</Text>;
      }}</TableContext.Consumer>
    </TableContext.Provider>
    <View style={{ height: 84 }}><Table label="Windowed table" virtualization={rows} data={[{id: 1}]} idKey="id"
      columns={[{ key: "id", header: <ReadAppearance name="Windowed" /> }]} /></View>
    <View style={{ height: 300 }}><Table label="Projects" density={spacious() ? "spacious" : "compact"} dividers="grid"
      verticalAlign="top" isStriped hasHover virtualization={rows} idKey="id" data={[{id: "project"}]}
      columns={[{ key: "id", header: "Project", renderCell: () => <View>
        <ReadAppearance name="Cell" />
        <NativeTable label="Details" textOverflow="truncate"><TableBody><TableRow><TableCell>
          <ReadAppearance name="Nested" />
        </TableCell></TableRow></TableBody></NativeTable>
        <Button label="Show dialog" onClick={() => dialog.set(true)} />
        <Dialog isOpen={dialog()} onOpenChange={next => dialog.set(next)}>
          <ReadAppearance name="Dialog" />
          <Button label="Close dialog" onClick={() => dialog.set(false)} />
        </Dialog>
        <Popover label="Details popup" isOpen={popover()} isModal={false} onOpenChange={next => popover.set(next)}
          content={<ReadAppearance name="Popup" />}>
          {trigger => <View><ReadAppearance name="Anchor" /><Button {...trigger} label="Show popup" /></View>}
        </Popover>
      </View> }]} /></View>
  </View>;
}

mount(App);
