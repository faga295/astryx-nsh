import { mount, signal, View } from "nsh";
import {
  Card,
  CommandPaletteItem,
  CommandPaletteList,
  HStack,
  Icon,
  Kbd,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const selected = signal("open-file");

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={480}>
        <Card padding={2}>
          <CommandPaletteList label="Command options">
            <CommandPaletteItem
              value="open-file"
              isSelected={selected() === "open-file"}
              onSelect={(value) => selected.set(value)}
            >
              <HStack gap={2} vAlign="center" justify="between" width="100%">
                <HStack gap={2} vAlign="center">
                  <Icon icon="document" size="sm" color="secondary" />
                  <Text>Open file</Text>
                </HStack>
                <Kbd keys="mod+p" />
              </HStack>
            </CommandPaletteItem>
            <CommandPaletteItem
              value="search-repo"
              isHighlighted={selected() !== "search-repo"}
              isSelected={selected() === "search-repo"}
              onSelect={(value) => selected.set(value)}
            >
              <HStack gap={2} vAlign="center" justify="between" width="100%">
                <HStack gap={2} vAlign="center">
                  <Icon icon="search" size="sm" color="secondary" />
                  <Text>Search repository</Text>
                </HStack>
                <Kbd keys="mod+shift+f" />
              </HStack>
            </CommandPaletteItem>
            <CommandPaletteItem
              value="deploy-prod"
              isDisabled
              onSelect={(value) => selected.set(value)}
            >
              <HStack gap={2} vAlign="center" justify="between" width="100%">
                <HStack gap={2} vAlign="center">
                  <Icon icon="rocket" size="sm" color="secondary" />
                  <Text>Deploy to production (locked)</Text>
                </HStack>
              </HStack>
            </CommandPaletteItem>
          </CommandPaletteList>
        </Card>
        <Text type="supporting" color="secondary">
          {`Selected item: ${selected()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
