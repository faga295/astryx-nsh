import { mount, signal, View } from "nsh";
import { Button, Icon, MobileNav, SideNavItem, SideNavSection } from "astryx-nsh";

const mainItems = [
  { label: "Dashboard", href: "/dashboard" },
  { label: "Projects", href: "/projects" },
  { label: "Analytics", href: "/analytics" },
] as const;

const settingsItems = [
  { label: "General", href: "/settings" },
  { label: "Team", href: "/team" },
] as const;

function App() {
  const isOpen = signal(false);
  const selected = signal<string>("Dashboard");

  return (
    <View class="p-6">
      <Button
        label="Open Navigation"
        icon={<Icon icon="menu" color="inherit" />}
        variant="ghost"
        onClick={() => isOpen.set(true)}
        isIconOnly
      />
      <MobileNav
        isOpen={isOpen()}
        onOpenChange={(next) => isOpen.set(next)}
        header="Navigation"
      >
        <SideNavSection title="Main">
          {mainItems.map(({ label, href }) => (
            <SideNavItem
              label={label}
              href={href}
              isSelected={selected() === label}
              onClick={(event) => {
                event.preventDefault();
                selected.set(label);
                isOpen.set(false);
              }}
            />
          ))}
        </SideNavSection>
        <SideNavSection title="Settings">
          {settingsItems.map(({ label, href }) => (
            <SideNavItem
              label={label}
              href={href}
              isSelected={selected() === label}
              onClick={(event) => {
                event.preventDefault();
                selected.set(label);
                isOpen.set(false);
              }}
            />
          ))}
        </SideNavSection>
      </MobileNav>
    </View>
  );
}

mount(App);
