import { mount, signal, View } from "nsh";
import {
  Card,
  CommandPaletteGroup,
  CommandPaletteItem,
  CommandPaletteList,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const selected = signal("home");

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={480}>
        <Card padding={2}>
          <CommandPaletteList label="Workspace commands">
            <CommandPaletteGroup heading="Navigation">
              <CommandPaletteItem
                value="home"
                isSelected={selected() === "home"}
                onSelect={(value) => selected.set(value)}
              >
                <Text>Go to Home</Text>
              </CommandPaletteItem>
              <CommandPaletteItem
                value="settings"
                isSelected={selected() === "settings"}
                onSelect={(value) => selected.set(value)}
              >
                <Text>Open Settings</Text>
              </CommandPaletteItem>
            </CommandPaletteGroup>
            <CommandPaletteGroup heading="Actions">
              <CommandPaletteItem
                value="new-file"
                isSelected={selected() === "new-file"}
                onSelect={(value) => selected.set(value)}
              >
                <Text>Create New File</Text>
              </CommandPaletteItem>
              <CommandPaletteItem
                value="export"
                isSelected={selected() === "export"}
                onSelect={(value) => selected.set(value)}
              >
                <Text>Export Report</Text>
              </CommandPaletteItem>
            </CommandPaletteGroup>
          </CommandPaletteList>
        </Card>
        <Text type="supporting" color="secondary">
          {`Selected command: ${selected()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
