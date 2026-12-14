import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  CommandPaletteEmpty,
  CommandPaletteInput,
  CommandPaletteItem,
  CommandPaletteList,
  Divider,
  Kbd,
  Text,
  VStack,
} from "astryx-nsh";

const COMMANDS = [
  { id: "new-project", label: "New project" },
  { id: "switch-branch", label: "Switch branch" },
  { id: "open-terminal", label: "Open terminal" },
  { id: "toggle-theme", label: "Toggle theme" },
];

function App() {
  const query = signal("");
  const selected = signal("");

  const filtered = () => {
    const q = query().trim().toLowerCase();
    return q
      ? COMMANDS.filter((item) => item.label.toLowerCase().includes(q))
      : COMMANDS;
  };

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={480}>
        <Card padding={2}>
          <CommandPaletteInput
            value={query()}
            onValueChange={(next) => query.set(next)}
            label="Filter commands"
            placeholder="Type to filter commands..."
            hasAutoFocus={false}
            endContent={
              query() ? (
                <Button
                  label="Clear"
                  variant="ghost"
                  size="sm"
                  onClick={() => query.set("")}
                />
              ) : (
                <Kbd keys="mod+k" />
              )
            }
          />
          <Divider />
          {filtered().length === 0 ? (
            <CommandPaletteEmpty>
              <Text type="supporting" color="secondary">
                No matching commands
              </Text>
            </CommandPaletteEmpty>
          ) : (
            <CommandPaletteList label="Filtered commands">
              {filtered().map((item) => (
                <CommandPaletteItem
                  value={item.id}
                  isSelected={selected() === item.id}
                  onSelect={(value) => selected.set(value)}
                >
                  <Text>{item.label}</Text>
                </CommandPaletteItem>
              ))}
            </CommandPaletteList>
          )}
        </Card>
        <Text type="supporting" color="secondary">
          {selected()
            ? `Selected: ${selected()}`
            : `Query: "${query()}" (${filtered().length} matches)`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
