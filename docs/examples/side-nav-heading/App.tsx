import { mount, signal, View } from "nsh";
import {
  Icon,
  NavHeadingMenu,
  NavHeadingMenuItem,
  NavIcon,
  SideNav,
  SideNavHeading,
  SideNavItem,
} from "astryx-nsh";

const workspaces = [
  { label: "Design System", description: "Components & tokens", icon: "box" },
  { label: "Analytics Hub", description: "Metrics & dashboards", icon: "chart" },
  { label: "Developer Docs", description: "Guides & API specs", icon: "book" },
] as const;

function App() {
  const workspace = signal<(typeof workspaces)[number]["label"]>("Design System");
  const selected = signal("Overview");

  return (
    <View class="p-6" style={{ height: 280 }}>
      <SideNav
        header={
          <SideNavHeading
            superheading="Acme Corp"
            heading={workspace()}
            subheading="v2.4 workspace"
            icon={<NavIcon icon={<Icon icon="box" size="sm" />} />}
            menu={
              <NavHeadingMenu size="md">
                {workspaces.map(({ label, description, icon }) => (
                  <NavHeadingMenuItem
                    label={label}
                    description={description}
                    icon={<Icon icon={icon} />}
                    onClick={() => workspace.set(label)}
                  />
                ))}
              </NavHeadingMenu>
            }
          />
        }
      >
        <SideNavItem
          label="Overview"
          icon="home"
          isSelected={selected() === "Overview"}
          onClick={() => selected.set("Overview")}
        />
        <SideNavItem
          label="Components"
          icon="apps"
          isSelected={selected() === "Components"}
          onClick={() => selected.set("Components")}
        />
        <SideNavItem
          label="Settings"
          icon="settings"
          isSelected={selected() === "Settings"}
          onClick={() => selected.set("Settings")}
        />
      </SideNav>
    </View>
  );
}

mount(App);
