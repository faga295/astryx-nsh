import { mount, Scroll, signal, Text, View, type ViewRef } from "nsh";
import { Button, Heading, Outline, OutlineTarget } from "astryx-nsh";

const sections = [
  { id: "overview", label: "Overview", level: 1 },
  { id: "installation", label: "Installation", level: 2 },
  { id: "shortcuts", label: "Keyboard shortcuts", level: 3 },
];

function App() {
  const viewport = signal<ViewRef | undefined>(undefined);
  const arrived = signal("Choose a section");
  return <View style={{ gap: 8 }}>
    <Outline items={sections} label="Guide contents" density="compact"
      scrollContainerRef={viewport()} onNavigateEnd={id => arrived.set("Reading " + id)} />
    <Text>{arrived()}</Text>
    <Scroll ref={node => viewport.set(node)} style={{ height: 140 }}>
      {sections.map(item => <View style={{ height: 140 }}>
        {item.id === "installation"
          ? <OutlineTarget id={item.id} label={item.label}>
              <Text>Installation checklist</Text>
              <Button label="Check installation" onClick={() => arrived.set("Installation checked")} />
            </OutlineTarget>
          : <Heading id={item.id} level={2}>{item.label}</Heading>}
      </View>)}
    </Scroll>
  </View>;
}
mount(App);
