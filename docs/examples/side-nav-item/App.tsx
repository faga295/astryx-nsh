import { mount, signal, View } from "nsh";
import { Badge, SideNav, SideNavItem } from "astryx-nsh";

function App() {
  const selected = signal("Dashboard");

  return (
    <View class="p-6" style={{ height: 340 }}>
      <SideNav>
        <SideNavItem
          label="Dashboard"
          icon="home"
          isSelected={selected() === "Dashboard"}
          onClick={() => selected.set("Dashboard")}
        />
        <SideNavItem
          label="Inbox"
          icon="notification"
          endContent={<Badge label="3" variant="info" />}
          isSelected={selected() === "Inbox"}
          onClick={() => selected.set("Inbox")}
        />
        <SideNavItem
          label="Bookmarks"
          icon="bookmark"
          selectedIcon="bookmarkFilled"
          isSelected={selected() === "Bookmarks"}
          onClick={() => selected.set("Bookmarks")}
        />
        <SideNavItem label="Projects" icon="folder" collapsible={true}>
          <SideNavItem
            label="Web App"
            isSelected={selected() === "Web App"}
            onClick={() => selected.set("Web App")}
          />
          <SideNavItem
            label="Mobile SDK"
            isSelected={selected() === "Mobile SDK"}
            onClick={() => selected.set("Mobile SDK")}
          />
        </SideNavItem>
        <SideNavItem label="Billing" icon="shield" isDisabled />
      </SideNav>
    </View>
  );
}

mount(App);
