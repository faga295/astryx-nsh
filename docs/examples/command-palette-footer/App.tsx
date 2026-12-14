import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  CommandPaletteFooter,
  CommandPaletteItem,
  CommandPaletteList,
  Divider,
  HStack,
  Kbd,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const showCustom = signal(false);
  const lastAction = signal("Ready");

  return (
    <View class="p-6">
      <VStack gap={4} maxWidth={480}>
        <Card padding={2}>
          <CommandPaletteList label="Quick actions">
            <CommandPaletteItem
              value="new-doc"
              onSelect={() => lastAction.set("Created new document")}
            >
              <Text>New document</Text>
            </CommandPaletteItem>
            <CommandPaletteItem
              value="open-settings"
              onSelect={() => lastAction.set("Opened settings")}
            >
              <Text>Open settings</Text>
            </CommandPaletteItem>
          </CommandPaletteList>
          <Divider />
          {showCustom() ? (
            <CommandPaletteFooter>
              <HStack gap={2} vAlign="center">
                <Kbd keys="mod+k" />
                <Text type="supporting" color="secondary">
                  {lastAction()}
                </Text>
                <Button
                  label="Reset"
                  variant="ghost"
                  size="sm"
                  onClick={() => lastAction.set("Ready")}
                />
              </HStack>
            </CommandPaletteFooter>
          ) : (
            <CommandPaletteFooter />
          )}
        </Card>
        <HStack gap={2} vAlign="center">
          <Button
            label={showCustom() ? "Show default hints" : "Show custom footer"}
            variant="secondary"
            size="sm"
            onClick={() => showCustom.set(!showCustom())}
          />
          <Text type="supporting" color="secondary">
            {lastAction()}
          </Text>
        </HStack>
      </VStack>
    </View>
  );
}

mount(App);
