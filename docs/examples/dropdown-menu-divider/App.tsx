import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuDivider,
  DropdownMenuItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const lastAction = signal("Select an action from the File menu");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "File" }} menuWidth={200}>
          <DropdownMenuItem
            label="New file"
            icon="document"
            onClick={() => lastAction.set("Last action: New file")}
          />
          <DropdownMenuItem
            label="Open..."
            icon="folder"
            onClick={() => lastAction.set("Last action: Open")}
          />
          <DropdownMenuDivider />
          <DropdownMenuItem
            label="Export"
            icon="download"
            onClick={() => lastAction.set("Last action: Export")}
          />
          <DropdownMenuItem
            label="Share"
            icon="share"
            onClick={() => lastAction.set("Last action: Share")}
          />
          <DropdownMenuDivider />
          <DropdownMenuItem
            label="Delete"
            icon="delete"
            variant="destructive"
            onClick={() => lastAction.set("Last action: Delete")}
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
