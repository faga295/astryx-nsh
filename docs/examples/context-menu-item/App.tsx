import { mount, signal, View } from "nsh";
import {
  Card,
  Center,
  ContextMenu,
  ContextMenuDivider,
  ContextMenuItem,
  Kbd,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const lastAction = signal("Right-click the card to choose an action");

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={420}>
        <ContextMenu
          presentation="adaptive"
          menuWidth={220}
          menuContent={
            <View>
              <ContextMenuItem
                label="Edit"
                description="Modify item details"
                icon="edit"
                endContent={<Kbd keys="mod+e" />}
                onClick={() => lastAction.set("Last action: Edit")}
              />
              <ContextMenuItem
                label="Duplicate"
                icon="copy"
                endContent={<Kbd keys="mod+d" />}
                onClick={() => lastAction.set("Last action: Duplicate")}
              />
              <ContextMenuItem
                label="Archive"
                icon="archive"
                isDisabled
                onClick={() => lastAction.set("Last action: Archive")}
              />
              <ContextMenuDivider />
              <ContextMenuItem
                label="Delete"
                icon="delete"
                variant="destructive"
                onClick={() => lastAction.set("Last action: Delete")}
              />
            </View>
          }
        >
          <Card padding={10}>
            <Center>
              <Text color="secondary">Long-press or right-click this area</Text>
            </Center>
          </Card>
        </ContextMenu>
        <Text type="supporting" color="secondary">
          {lastAction()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
