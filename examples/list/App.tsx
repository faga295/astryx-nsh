import { mount, signal, Text, View } from "nsh";
import { createSwipe, List, ListItem } from "astryx-nsh";

function App() {
  const current = signal("Overview");
  const opens = signal(0);
  const swipeStatus = signal("No swipe action");
  const draftSwipe = createSwipe({
    trailing: [{
      id: "archive",
      label: "Archive",
      onActivate: ({ id, itemKey }) => swipeStatus.set(`${id}:${itemKey}`),
    }],
  });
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
          isSelected={current() === "Overview"}
          onClick={() => open("Overview")}
        />
        <ListItem label="Members" isDisabled onClick={() => open("Members")} />
        <ListItem
          label="Reports"
          href="/reports"
          endContent={<Text>New</Text>}
          isSelected={current() === "Reports"}
          onClick={() => open("Reports")}
        />
      </List>
      <List header="Setup steps" density="compact" edge="flush" listStyle="decimal" start={2}>
        <ListItem label="Choose a workspace" />
        <ListItem label="Invite teammates" />
      </List>
      <Text>{`Opened: ${current()} (${opens()})`}</Text>
      <List header="Swipe actions">
        <ListItem label="Draft proposal" description="Swipe to reveal Archive" itemKey="draft" swipe={draftSwipe} />
      </List>
      <Text>{swipeStatus()}</Text>
    </View>
  );
}

mount(App);
