import { mount, Text, View } from "nsh";
import { Icon, NavIcon, TopNav, TopNavHeading } from "astryx-nsh";

function App() {
  return (
    <View class="gap-4 p-6">
      <TopNav
        heading={
          <TopNavHeading
            logo={<NavIcon icon="search" />}
            heading="Astryx"
            subheading="Studio"
          />
        }
      />
      <View class="flex-row items-center gap-3">
        <NavIcon icon="search" />
        <NavIcon icon={<Icon icon="calendar" size="sm" />} />
        <NavIcon icon={<Text>A</Text>} />
      </View>
    </View>
  );
}

mount(App);
