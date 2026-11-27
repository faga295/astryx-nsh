import { mount, signal, Text, View } from "nsh";
import {
  Button,
  DropdownMenu,
  DropdownMenuDivider,
  DropdownMenuItem,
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

  return (
    <View class="flex-1 gap-4 p-6">
      <View class="flex-row gap-4">
        <Button label="Back" onClick={() => select("Back")} />
        <DropdownMenu
          label="Project actions"
          open={open()}
          onOpenChange={({ open: next }) => open.set(next)}
        >
          <DropdownMenuItem label="Rename" onSelect={() => select("Rename")} />
          <DropdownMenuItem label="Duplicate" disabled onSelect={() => select("Duplicate")} />
          <DropdownMenuSubMenu label="Share">
            <DropdownMenuItem label="Copy link" onSelect={() => select("Copy link")} />
          </DropdownMenuSubMenu>
          <DropdownMenuDivider />
          <DropdownMenuItem
            label="Show archived"
            checked={showArchived()}
            closeOnSelect={false}
            onSelect={() => showArchived.set(!showArchived())}
          />
          <DropdownMenuItem label="Archive" variant="destructive" onSelect={() => select("Archive")} />
        </DropdownMenu>
        <Button label="Refresh" onClick={() => select("Refresh")} />
      </View>
      <Text>{result()}</Text>
      <Text>{`Actions: ${selections()}`}</Text>
      <Text>{showArchived() ? "Showing all projects" : "Showing active projects"}</Text>
      <View class="flex-1" />
      <View class="w-full flex-row justify-end">
        <DropdownMenu align="end" label="More actions">
          <DropdownMenuItem label="Export" onSelect={() => select("Export")} />
        </DropdownMenu>
      </View>
    </View>
  );
}

mount(App);
