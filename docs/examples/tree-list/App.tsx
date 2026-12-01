import { mount, signal, Text, View } from "nsh";
import { TreeList } from "astryx-nsh";

function App() {
  const file = signal("Choose a file");
  return <View class="p-4 gap-4">
    <TreeList header="Files" items={[
      { id: "docs", label: "Documents", isExpanded: true, children: [
        { id: "notes", label: "Notes", description: "Meeting notes",
          isSelected: file() === "Notes", onClick: () => file.set("Notes") },
        { id: "private", label: "Private folder", isDisabled: true }
      ] },
      { id: "images", label: "Images", onClick: () => file.set("Images"), isSelected: file() === "Images" }
    ]} />
    <Text>{file()}</Text>
  </View>;
}
mount(App);
