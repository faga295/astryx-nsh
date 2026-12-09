import { mount, signal, View } from "nsh";
import { TopNav, TopNavHeading, TopNavItem } from "astryx-nsh";

function App() {
  const selected = signal("Home");
  return (
    <View class="p-6">
      <TopNav
        label="Navigation"
        heading={<TopNavHeading heading="My App" />}
      >
        <TopNavItem
          label="Home"
          href="#"
          isSelected={selected() === "Home"}
          onClick={(event) => {
            event.preventDefault();
            selected.set("Home");
          }}
        />
        <TopNavItem
          label="Projects"
          href="#"
          isSelected={selected() === "Projects"}
          onClick={(event) => {
            event.preventDefault();
            selected.set("Projects");
          }}
        />
      </TopNav>
    </View>
  );
}

mount(App);
