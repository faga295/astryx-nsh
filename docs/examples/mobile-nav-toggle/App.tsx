import { mount, signal, View } from "nsh";
import {
  AppShell,
  Heading,
  HStack,
  MobileNav,
  MobileNavToggle,
  SideNavItem,
  SideNavSection,
  Text,
  TopNav,
  TopNavHeading,
  VStack,
} from "astryx-nsh";

const pages = [
  { label: "Overview", icon: "home" },
  { label: "Projects", icon: "box" },
  { label: "Reports", icon: "chart" },
] as const;

function App() {
  const selected = signal<(typeof pages)[number]["label"]>("Overview");
  const toggleCount = signal(0);

  return (
    <View class="p-6" style={{ height: 300 }}>
      <AppShell
        contentPadding={4}
        topNav={
          <TopNav
            label="Mobile header"
            heading={
              <HStack gap={2} vAlign="center">
                <MobileNavToggle
                  label="Toggle workspace menu"
                  onClick={() => toggleCount.set(toggleCount() + 1)}
                />
                <TopNavHeading heading="Workspace" />
              </HStack>
            }
          />
        }
        mobileNav={{
          breakpoint: "2xl",
          defaultIsMobile: true,
          hasToggle: false,
          content: (
            <MobileNav header="Workspace">
              <SideNavSection title="Navigation">
                {pages.map(({ label, icon }) => (
                  <SideNavItem
                    label={label}
                    icon={icon}
                    isSelected={selected() === label}
                    onClick={() => selected.set(label)}
                  />
                ))}
              </SideNavSection>
            </MobileNav>
          ),
        }}
      >
        <VStack gap={2}>
          <Heading level={3}>{selected()}</Heading>
          <Text type="supporting">
            {`Activate the menu button to open the navigation drawer (toggled ${toggleCount()}).`}
          </Text>
        </VStack>
      </AppShell>
    </View>
  );
}

mount(App);
