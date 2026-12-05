import { mount, signal, Text, View } from "nsh";
import { Badge, Icon, Item } from "astryx-nsh";

function App() {
  const selected = signal("search");

  return (
    <View class="w-96 gap-2 p-6">
      <Item
        startContent={<Icon icon="search" size="sm" />}
        label="Search index"
        description="Updated 2 minutes ago"
        endContent={<Badge variant="success" label="Active" />}
        isSelected={selected() === "search"}
        onClick={() => selected.set("search")}
      />
      <Item
        startContent={<Icon icon="clock" size="sm" />}
        label="Scheduled backups"
        description="Runs nightly at 02:00 UTC"
        endContent={<Badge label="Daily" />}
        isSelected={selected() === "backups"}
        onClick={() => selected.set("backups")}
      />
      <Item
        startContent={<Icon icon="wrench" size="sm" />}
        label="Inline status row"
        description="Compact single-line layout"
        layout="inline"
        density="compact"
        isSelected={selected() === "inline"}
        onClick={() => selected.set("inline")}
      />
      <Item
        startContent={<Icon icon="info" size="sm" />}
        label="Legacy webhooks"
        description="Disabled in this workspace"
        isDisabled
        onClick={() => selected.set("webhooks")}
      />
      <Text>{`Active row: ${selected()}`}</Text>
    </View>
  );
}

mount(App);
