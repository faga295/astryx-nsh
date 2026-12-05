import { mount, signal, Text, View } from "nsh";
import {
  ContextMenu,
  ContextMenuCheckboxItem,
  ContextMenuDivider,
  ContextMenuItem,
} from "astryx-nsh";

function App() {
  const lastAction = signal("None");
  const showHidden = signal(false);
  const isOpen = signal(false);

  return (
    <View class="w-96 gap-4 p-6">
      <ContextMenu
        label="File actions"
        menuWidth={200}
        onOpenChange={(next) => isOpen.set(next)}
        menuContent={
          <View>
            <ContextMenuItem label="Rename" onClick={() => lastAction.set("Rename")} />
            <ContextMenuItem label="Copy path" onClick={() => lastAction.set("Copy path")} />
            <ContextMenuDivider />
            <ContextMenuCheckboxItem
              label="Show hidden files"
              value={showHidden()}
              onChange={(next) => showHidden.set(next)}
            />
            <ContextMenuDivider />
            <ContextMenuItem
              label="Delete"
              variant="destructive"
              onClick={() => lastAction.set("Delete")}
            />
          </View>
        }
      >
        <View class="h-24 items-center justify-center rounded-lg border border-neutral-300 bg-neutral-100 p-4">
          <Text>Right-click or long-press this surface</Text>
        </View>
      </ContextMenu>

      <View class="flex-row items-center gap-2">
        <Text>Inline trigger:</Text>
        <ContextMenu
          label="Token actions"
          triggerAs="span"
          items={[
            { id: "inspect", label: "Inspect token", onClick: () => lastAction.set("Inspect token") },
            { id: "copy", label: "Copy token", onClick: () => lastAction.set("Copy token") },
          ]}
        >
          <View class="rounded-md bg-neutral-200 px-2 py-1">
            <Text>release-v2</Text>
          </View>
        </ContextMenu>
      </View>

      <Text>{`Last action: ${lastAction()}`}</Text>
      <Text>{`Hidden files: ${showHidden() ? "shown" : "hidden"} · Menu open: ${isOpen()}`}</Text>
    </View>
  );
}

mount(App);
