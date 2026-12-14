import { mount, signal, View } from "nsh";
import { Icon, Stack, Text, TopNav, TopNavHeading, TopNavItem, VStack } from "astryx-nsh";

const links = [
  { label: "Home", icon: "home", href: "#home" },
  { label: "Projects", icon: "box", href: "#projects" },
  { label: "Analytics", icon: "chart", href: "#analytics" },
] as const;

function App() {
  const selected = signal<string>("Home");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <Stack width={600} maxWidth="100%">
          <TopNav
            label="Primary navigation"
            heading={<TopNavHeading heading="Console" />}
            startContent={
              <>
                {links.map(({ label, icon, href }) => (
                  <TopNavItem
                    label={label}
                    icon={<Icon icon={icon} size="sm" />}
                    href={href}
                    isSelected={selected() === label}
                    onClick={(event) => {
                      event.preventDefault();
                      selected.set(label);
                    }}
                  />
                ))}
                <TopNavItem
                  label="Admin"
                  icon={<Icon icon="shield" size="sm" />}
                  isDisabled
                />
              </>
            }
            endContent={
              <TopNavItem
                label="Settings"
                icon={<Icon icon="settings" size="sm" />}
                isIconOnly
                tooltip="Workspace settings"
                isSelected={selected() === "Settings"}
                onClick={() => selected.set("Settings")}
              />
            }
          />
        </Stack>
        <Text type="supporting">{`Active item: ${selected()}`}</Text>
      </VStack>
    </View>
  );
}

mount(App);
