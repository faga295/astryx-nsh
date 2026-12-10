import { mount, View } from "nsh";
import {
  Button,
  Icon,
  Stack,
  ToastViewport,
  TopNav,
  TopNavHeading,
  TopNavItem,
  TopNavMenu,
  useToast,
} from "astryx-nsh";

function TopNavMenuDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <Stack width={600} maxWidth="100%">
        <TopNav
          label="Menu demo"
          heading={<TopNavHeading heading="Platform" />}
          startContent={
            <>
              <TopNavItem label="Home" href="#" isSelected />
              <TopNavMenu
                label="Tools"
                items={[
                  {
                    title: "Analytics",
                    description: "View traffic and engagement metrics",
                    icon: <Icon icon="chart" />,
                    href: "#analytics",
                  },
                  {
                    title: "Team Members",
                    description: "Manage your team and permissions",
                    icon: <Icon icon="users" />,
                    href: "#team",
                  },
                  {
                    title: "Settings",
                    description: "Configure your workspace",
                    icon: <Icon icon="settings" />,
                    href: "#settings",
                  },
                ]}
              />
            </>
          }
          endContent={
            <Button
              label="Search"
              variant="ghost"
              icon={<Icon icon="search" color="inherit" />}
              isIconOnly
              onClick={() =>
                showToast({ body: "Demo: search would open here" })
              }
            />
          }
        />
      </Stack>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <TopNavMenuDemo />
    </ToastViewport>
  );
}

mount(App);
