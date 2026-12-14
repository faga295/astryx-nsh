import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuDivider,
  DropdownMenuItem,
  Kbd,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const lastAction = signal("Open Actions to trigger an item");
  const pins = signal(0);

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "Actions" }} menuWidth={240}>
          <DropdownMenuItem
            label="Edit"
            description="Open the inline editor"
            icon="edit"
            endContent={<Kbd keys="mod+e" />}
            onClick={() => lastAction.set("Triggered: Edit")}
          />
          <DropdownMenuItem
            label="Pin to top"
            description="Keeps menu open on click"
            icon="bookmark"
            hasCloseOnSelect={false}
            onClick={() => {
              pins.set(pins() + 1);
              lastAction.set(`Pinned (${pins()}x)`);
            }}
          />
          <DropdownMenuItem
            label="Archive"
            icon="archive"
            isDisabled
            onClick={() => lastAction.set("Triggered: Archive")}
          />
          <DropdownMenuDivider />
          <DropdownMenuItem
            label="Delete"
            icon="delete"
            variant="destructive"
            onClick={() => lastAction.set("Triggered: Delete")}
          />
        </DropdownMenu>
        <Text type="supporting" color="secondary">
          {lastAction()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
