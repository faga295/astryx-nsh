import { mount, signal, View } from "nsh";
import { TreeList } from "astryx-nsh";

function App() {
  const selected = signal<string | null>(null);
  return (
    <View class="p-6">
      <TreeList
        items={[
          {
            id: "1",
            label: "Documents",
            children: [
              {
                id: "1a",
                label: "Report.pdf",
                isSelected: selected() === "1a",
                onClick: () => selected.set("1a"),
              },
              {
                id: "1b",
                label: "Notes.md",
                isSelected: selected() === "1b",
                onClick: () => selected.set("1b"),
              },
            ],
          },
          {
            id: "2",
            label: "Images",
            children: [
              {
                id: "2a",
                label: "Photo.jpg",
                isSelected: selected() === "2a",
                onClick: () => selected.set("2a"),
              },
            ],
          },
          {
            id: "3",
            label: "README.md",
            isSelected: selected() === "3",
            onClick: () => selected.set("3"),
          },
        ]}
      />
    </View>
  );
}

mount(App);
