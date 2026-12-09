import { mount, signal, View } from "nsh";
import { Button, Icon, MobileNav, SideNavItem, SideNavSection } from "astryx-nsh";

const items = ["Dashboard", "Projects", "Settings"] as const;

function App() {
  const isOpen = signal(false);
  const selected = signal<string>("Dashboard");

  return (
    <View class="p-6">
      <Button
        label="Open Navigation"
        icon={<Icon icon="menu" />}
        onClick={() => isOpen.set(true)}
      />
      <MobileNav
        isOpen={isOpen()}
        onOpenChange={(next) => isOpen.set(next)}
        header="Navigation"
      >
        <SideNavSection title="Main">
          {items.map((label) => (
            <SideNavItem
              label={label}
              isSelected={selected() === label}
              onClick={() => {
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
