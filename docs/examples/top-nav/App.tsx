import { mount, signal, Text, View } from "nsh";
import { TopNav, TopNavHeading, TopNavItem } from "astryx-nsh";

function App() {
  const section = signal("Overview");
  return <View class="gap-4 p-6">
    <TopNav
      heading={<TopNavHeading heading="Astryx" subheading="Studio" />}
      startContent={
        <View class="flex-row gap-2">
          <TopNavItem label="Overview" isSelected={section() === "Overview"} onClick={() => section.set("Overview")} />
          <TopNavItem label="Components" isSelected={section() === "Components"} onClick={() => section.set("Components")} />
        </View>
      }
      endContent={<TopNavItem label="Help" onClick={() => section.set("Help")} />}
    />
    <Text>{"Section: " + section()}</Text>
  </View>;
}

mount(App);
