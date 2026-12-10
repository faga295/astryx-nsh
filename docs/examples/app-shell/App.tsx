import { mount, signal, View } from "nsh";
import {
  AppShell,
  Heading,
  Icon,
  NavIcon,
  SideNav,
  SideNavHeading,
  SideNavItem,
  Text,
  VStack,
} from "astryx-nsh";

const pages = [
  {
    id: "Home",
    icon: "home",
    heading: "Page Content",
    body: "Welcome back. Review your workspace overview, recent updates, and quick shortcuts from the navigation rail.",
  },
  {
    id: "Reports",
    icon: "chart",
    heading: "Reports",
    body: "Track weekly usage metrics, throughput trends, and scheduled exports across active projects.",
  },
  {
    id: "Documents",
    icon: "document",
    heading: "Documents",
    body: "Browse shared specifications, release notes, and design references stored in this workspace.",
  },
  {
    id: "Team",
    icon: "users",
    heading: "Team",
    body: "Manage workspace members, access roles, and pending invitations from one place.",
  },
] as const;

function App() {
  const active = signal<(typeof pages)[number]["id"]>("Home");
  const current = () => pages.find((p) => p.id === active()) ?? pages[0];

  return (
    <View class="h-full w-full">
      <AppShell
        contentPadding={6}
        sideNav={
          <SideNav
            header={
              <SideNavHeading
                heading="App Shell"
                icon={<NavIcon icon={<Icon icon="box" />} />}
              />
            }
          >
            {pages.map((item) => (
              <SideNavItem
                label={item.id}
                icon={item.icon}
                isSelected={active() === item.id}
                onClick={() => active.set(item.id)}
              />
            ))}
          </SideNav>
        }
      >
        <VStack gap={3}>
          <Heading level={2}>{current().heading}</Heading>
          <Text type="body">{current().body}</Text>
        </VStack>
      </AppShell>
    </View>
  );
}

mount(App);
