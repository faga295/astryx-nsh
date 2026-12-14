import { mount, signal, View } from "nsh";
import { Badge, SideNav, SideNavItem, SideNavSection } from "astryx-nsh";

function App() {
  const selected = signal("Overview");

  return (
    <View class="p-6" style={{ height: 340 }}>
      <SideNav
        footer={
          <SideNavSection title="Utilities" isHeaderHidden>
            <SideNavItem
              label="Help & Docs"
              icon="help"
              isSelected={selected() === "Help & Docs"}
              onClick={() => selected.set("Help & Docs")}
            />
            <SideNavItem
              label="Settings"
              icon="settings"
              isSelected={selected() === "Settings"}
              onClick={() => selected.set("Settings")}
            />
          </SideNavSection>
        }
      >
        <SideNavSection
          title="Workspace"
          subtitle="Active views"
          endContent={<Badge label="3" variant="neutral" />}
        >
          <SideNavItem
            label="Overview"
            icon="home"
            isSelected={selected() === "Overview"}
            onClick={() => selected.set("Overview")}
          />
          <SideNavItem
            label="Projects"
            icon="box"
            isSelected={selected() === "Projects"}
            onClick={() => selected.set("Projects")}
          />
          <SideNavItem
            label="Reports"
            icon="chart"
            isSelected={selected() === "Reports"}
            onClick={() => selected.set("Reports")}
          />
        </SideNavSection>
        <SideNavSection title="Team" subtitle="Members & roles">
          <SideNavItem
            label="Directory"
            icon="users"
            isSelected={selected() === "Directory"}
            onClick={() => selected.set("Directory")}
          />
        </SideNavSection>
      </SideNav>
    </View>
  );
}

mount(App);
