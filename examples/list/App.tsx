import { mount, signal, Text, View } from "nsh";
import { List, ListItem } from "astryx-nsh";

function App() {
  const current = signal("Overview");
  const opens = signal(0);
  const open = (name: string) => {
    current.set(name);
    opens.update((count) => count + 1);
  };

  return (
    <View class="flex-1 gap-4 p-6">
      <List header="Workspace" hasDividers>
        <ListItem
          label="Overview"
          description="Activity and recent files"
          interactive
          selected={current() === "Overview"}
          onPress={() => open("Overview")}
        />
        <ListItem label="Members" interactive disabled onPress={() => open("Members")} />
        <ListItem
          label="Reports"
          href="/reports"
          endContent={<Text>New</Text>}
          selected={current() === "Reports"}
          onPress={() => open("Reports")}
        />
      </List>
      <List header="Setup steps" density="compact" edge="flush" listStyle="decimal" start={2}>
        <ListItem label="Choose a workspace" />
        <ListItem label="Invite teammates" />
      </List>
      <Text>{`Opened: ${current()} (${opens()})`}</Text>
    </View>
  );
}

mount(App);
