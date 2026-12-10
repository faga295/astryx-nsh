import { mount, signal, View } from "nsh";
import { SideNav, SideNavHeading, SideNavItem, SideNavSection } from "astryx-nsh";

function App() {
  const selected = signal("Dashboard");

  const select = (label: string) => (event: { preventDefault(): void }) => {
    event.preventDefault();
    selected.set(label);
  };

  return (
    <View class="p-6" style={{ height: 420 }}>
      <SideNav
        header={<SideNavHeading heading="My App" headingHref="/" />}
        footer={
          <SideNavSection title="Support" isHeaderHidden>
            <SideNavItem
              label="Help & docs"
              icon="info"
              href="/help"
              isSelected={selected() === "Help & docs"}
              onClick={select("Help & docs")}
            />
            <SideNavItem
              label="Settings"
              icon="settings"
              href="/settings"
              isSelected={selected() === "Settings"}
              onClick={select("Settings")}
            />
          </SideNavSection>
        }
      >
        <SideNavSection title="Main">
          <SideNavItem
            label="Dashboard"
            icon="home"
            href="/dashboard"
            isSelected={selected() === "Dashboard"}
            onClick={select("Dashboard")}
          />
          <SideNavItem
            label="Projects"
            icon="box"
            href="/projects"
            isSelected={selected() === "Projects"}
            onClick={select("Projects")}
          />
          <SideNavItem
            label="Analytics"
            icon="chart"
            href="/analytics"
            isSelected={selected() === "Analytics"}
            onClick={select("Analytics")}
          />
        </SideNavSection>
        <SideNavSection title="Documents">
          <SideNavItem
            label="All Documents"
            icon="document"
            href="/documents"
            isSelected={selected() === "All Documents"}
            onClick={select("All Documents")}
          />
        </SideNavSection>
      </SideNav>
    </View>
  );
}

mount(App);
