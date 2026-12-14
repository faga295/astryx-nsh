import { mount, signal, View } from "nsh";
import {
  Icon,
  NavIcon,
  SideNav,
  SideNavCollapseButton,
  SideNavHeading,
  SideNavItem,
} from "astryx-nsh";

const items = [
  { label: "Dashboard", icon: "home" },
  { label: "Projects", icon: "folder" },
  { label: "Analytics", icon: "chart" },
  { label: "Settings", icon: "settings" },
] as const;

function App() {
  const selected = signal<(typeof items)[number]["label"]>("Dashboard");
  const isCollapsed = signal(false);

  return (
    <View class="p-6" style={{ height: 340 }}>
      <SideNav
        collapsible={{
          isCollapsed: isCollapsed(),
          onCollapsedChange: (next) => isCollapsed.set(next),
          hasButton: false,
        }}
        header={
          <SideNavHeading
            heading="Workspace"
            icon={<NavIcon icon={<Icon icon="box" size="sm" />} />}
          />
        }
        footerIcons={
          <SideNavCollapseButton
            label={isCollapsed() ? "Expand sidebar" : "Collapse sidebar"}
          />
        }
      >
        {items.map(({ label, icon }) => (
          <SideNavItem
            label={label}
            icon={icon}
            isSelected={selected() === label}
            onClick={() => selected.set(label)}
          />
        ))}
      </SideNav>
    </View>
  );
}

mount(App);
