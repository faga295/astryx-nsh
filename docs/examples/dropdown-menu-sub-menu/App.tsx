import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuDivider,
  DropdownMenuItem,
  DropdownMenuSubMenu,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const lastAction = signal("Open Document to explore nested submenus");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "Document" }} menuWidth={220}>
          <DropdownMenuItem
            label="Rename"
            icon="edit"
            onClick={() => lastAction.set("Selected: Rename")}
          />
          <DropdownMenuSubMenu
            label="Share"
            description="Collaborators and links"
            icon="share"
            presentation="adaptive"
          >
            <DropdownMenuItem
              label="Copy link"
              icon="copy"
              onClick={() => lastAction.set("Selected: Share > Copy link")}
            />
            <DropdownMenuItem
              label="Invite people"
              icon="users"
              onClick={() => lastAction.set("Selected: Share > Invite people")}
            />
          </DropdownMenuSubMenu>
          <DropdownMenuSubMenu
            label="Export as"
            icon="download"
            presentation="adaptive"
          >
            <DropdownMenuItem
              label="Markdown (.md)"
              icon="document"
              onClick={() => lastAction.set("Selected: Export as > Markdown")}
            />
            <DropdownMenuItem
              label="JSON (.json)"
              icon="code"
              onClick={() => lastAction.set("Selected: Export as > JSON")}
            />
          </DropdownMenuSubMenu>
          <DropdownMenuDivider />
          <DropdownMenuItem
            label="Delete"
            icon="delete"
            variant="destructive"
            onClick={() => lastAction.set("Selected: Delete")}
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
