import { mount, signal, View } from "nsh";
import { SideNav, SideNavItem } from "astryx-nsh";

function App() {
  const selected = signal("Dashboard");
  return (
    <View class="h-80 p-6">
      <SideNav>
        <SideNavItem
          label="Dashboard"
          isSelected={selected() === "Dashboard"}
          onClick={() => selected.set("Dashboard")}
        />
        <SideNavItem
          label="Projects"
          isSelected={selected() === "Projects"}
          onClick={() => selected.set("Projects")}
        />
        <SideNavItem
          label="Settings"
          isSelected={selected() === "Settings"}
          onClick={() => selected.set("Settings")}
        />
      </SideNav>
    </View>
  );
}

mount(App);
