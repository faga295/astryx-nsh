import { mount, signal, Text, View } from "nsh";
import {
  Button,
  DropdownMenu,
  DropdownMenuDivider,
  DropdownMenuItem,
  DropdownMenuCheckboxItem,
  DropdownMenuSubMenu,
} from "astryx-nsh";

function App() {
  const open = signal(false);
  const showArchived = signal(false);
  const result = signal("No action selected");
  const selections = signal(0);
  const select = (label: string) => {
    result.set(label);
    selections.set(selections() + 1);
  };

  const actions = (
    <>
      <DropdownMenuItem label="Rename" onClick={() => select("Rename")} />
      <DropdownMenuItem label="Duplicate" isDisabled onClick={() => select("Duplicate")} />
      <DropdownMenuSubMenu label="Share" menuDataTestId="share-menu">
        <DropdownMenuItem label="Copy link" onClick={() => select("Copy link")} />
      </DropdownMenuSubMenu>
      <DropdownMenuDivider />
      <DropdownMenuCheckboxItem
        label="Show archived"
        value={showArchived()}
        onChange={(next) => showArchived.set(next)}
      />
      <DropdownMenuItem label="Archive" variant="destructive" onClick={() => select("Archive")} />
    </>
  );

  return (
    <View class="flex-1 gap-4 p-6">
      <View class="flex-row gap-4">
        <Button label="Back" onClick={() => select("Back")} />
        <DropdownMenu
          button={{ label: "Project actions" }}
          isMenuOpen={open()}
          onOpenChange={(next) => open.set(next)}
        >
          {actions}
        </DropdownMenu>
        <Button label="Refresh" onClick={() => select("Refresh")} />
      </View>
      <Text>{result()}</Text>
      <Text>{`Actions: ${selections()}`}</Text>
      <Text>{showArchived() ? "Showing all projects" : "Showing active projects"}</Text>
      <View class="flex-1" />
      <View class="w-full flex-row justify-end">
        <DropdownMenu
          alignment="end"
          renderTrigger={(props) => <Button label="More actions" {...props} />}
          items={[{ id: "export", label: <Text>Export</Text>, icon: <Text>↓</Text>, onClick: () => select("Export") }]}
        />
      </View>
    </View>
  );
}

mount(App);
