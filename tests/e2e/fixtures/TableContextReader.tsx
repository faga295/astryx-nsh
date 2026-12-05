import {mount, signal, Text, View} from "nsh";
import {Button, TableContext, TableContextProvider, type TableContextValue} from "astryx-nsh";

function Counter(props: {name?: string}) {
  const count = signal(0);
  return <Button label={(props.name ?? "Count") + " " + count()} onClick={() => count.update(n => n + 1)} />;
}

function App() {
  const spacious = signal(false);
  const clear = signal(false);
  const alternate = signal(false);
  const appearance = (): TableContextValue => ({
    density: spacious() ? "spacious" : "compact", dividers: "rows", isStriped: false,
    hasHover: true, verticalAlign: "top", textOverflow: "wrap",
  });
  const read = (value: TableContextValue | null) => <View>
    <Text>{value ? "Density " + value.density : "Outside table"}</Text>
    <Counter />
  </View>;
  const replacement = (value: TableContextValue | null) => <Text>{"Replacement " + value?.density}</Text>;
  return <View>
    <Button label="Toggle density" onClick={() => spacious.set(!spacious())} />
    <Button label="Toggle provider" onClick={() => clear.set(!clear())} />
    <Button label="Replace reader" onClick={() => alternate.set(!alternate())} />
    <TableContextProvider value={clear() ? null : appearance()}>
      <TableContext children={alternate() ? replacement : read} />
      <TableContext>{value => {
        const density = value?.density ?? "none";
        return <View><Text>{"Eager " + density}</Text><Counter name="Eager count" /></View>;
      }}</TableContext>
      <TableContext>{value => {
        if (value === null) return "Null snapshot";
        const {density, ...rest} = value;
        return <Text>{"Snapshot " + density + " " + Object.keys(rest).sort().join(",")}</Text>;
      }}</TableContext>
    </TableContextProvider>
  </View>;
}
mount(App);
