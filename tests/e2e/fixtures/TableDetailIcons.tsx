import { mount, Scroll, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, useTableRowExpansion } from "astryx-nsh/Table";
import { Theme, defineTheme } from "astryx-nsh/Theme";

function Sample(props: {name: string}) {
  const rows = [{name: props.name}];
  const expanded = signal(false);
  const detail = useTableRowExpansion<typeof rows[number]>({
    get expandedKeys() { return new Set(expanded() ? [props.name] : []); },
    getRowKey: row => row.name,
    getRowLabel: row => row.name,
    onToggle: () => expanded.set(!expanded()),
    renderExpanded: row => <Text>{"Details of " + row.name}</Text>,
  });
  return <Table label={props.name} data={rows} idKey="name" columns={[{key: "name"}]} plugins={{detail}} />;
}

function App() {
  const hidden = signal(false);
  const named = signal(false);
  const staticArt = signal(false);
  const icons = defineTheme({
    name: "row icons",
    iconVariants: ["filled"],
    componentIcons: { "table-row-expand": ({expanded}) =>
      expanded ? {icon: "menu", size: "lg", variant: "filled"} : {size: "sm"} },
    icons: {
      chevronRight: ({size}) => <View testID={"chevron-" + size} style={{width: "100%", height: "100%"}} />,
      menu: ({size, variant}) => <View testID={"menu-" + size + "-" + variant} style={{width: "100%", height: "100%"}} />,
    },
  });
  const blank = defineTheme({name: "blank", componentIcons: {"table-row-expand": null}});
  const namedIcon = defineTheme({name: "named", componentIcons: {"table-row-expand": "menu"}});
  const sharedArt = defineTheme({name: "static art", componentIcons: {"table-row-expand": "menu"},
    icons: {menu: <View testID="static-menu" style={{width: 12, height: 12}} />}});
  return <Scroll style={{flex: 1}}>
    <View style={{flexDirection: "row"}}>
      <Button label="Use named icon" onClick={() => named.set(true)} />
      <Button label="Switch outer theme" onClick={() => hidden.set(!hidden())} />
      <Button label="Use static artwork" onClick={() => staticArt.set(true)} />
    </View>
    <Theme theme={hidden() ? blank : staticArt() ? sharedArt : named() ? namedIcon : icons}>
      <Sample name="Design" />
      <Theme theme={blank}><Sample name="Archive" /></Theme>
      <Sample name="Docs" />
    </Theme>
    <Sample name="Default" />
  </Scroll>;
}
mount(App);
