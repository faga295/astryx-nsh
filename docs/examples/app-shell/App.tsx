import { mount, signal, View } from "nsh";
import {
  AppShell,
  Heading,
  SideNav,
  SideNavItem,
  Text,
  TopNav,
  TopNavHeading,
  VStack,
} from "astryx-nsh";

function App() {
  const page = signal("Dashboard");

  return (
    <View class="h-80 w-full">
      <AppShell
        variant="surface"
        contentPadding={4}
        topNav={
          <TopNav
            label="Navigation"
            heading={<TopNavHeading heading="My App" />}
          />
        }
        sideNav={
          <SideNav>
            <SideNavItem
              label="Dashboard"
              isSelected={page() === "Dashboard"}
              onClick={() => page.set("Dashboard")}
            />
            <SideNavItem
              label="Settings"
              isSelected={page() === "Settings"}
              onClick={() => page.set("Settings")}
            />
            <SideNavItem
              label="Help"
              isSelected={page() === "Help"}
              onClick={() => page.set("Help")}
            />
          </SideNav>
        }
      >
        <VStack gap={3}>
          <Heading level={2}>{page()}</Heading>
          <Text type="body" color="secondary">
            Welcome back. Here is an overview of your workspace.
          </Text>
        </VStack>
      </AppShell>
    </View>
  );
}

mount(App);
