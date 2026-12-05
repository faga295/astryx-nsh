import { mount, signal, Text, View } from "nsh";
import { TopNav, TopNavMenu } from "astryx-nsh";

function App() {
  const last = signal("None");
  return <View class="gap-3 p-6">
    <TopNav>
      <TopNavMenu
        label="Resources"
        items={[
          { title: "Documentation", description: "Guides and API references", onClick: () => last.set("Documentation") },
          { title: "Changelog", description: "Release history", onClick: () => last.set("Changelog") },
        ]}
      />
    </TopNav>
    <Text>{"Picked: " + last()}</Text>
  </View>;
}

mount(App);
