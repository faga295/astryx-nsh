import { mount, signal, View } from "nsh";
import { Icon, Stack, Tab, TabList, TabMenu, Text } from "astryx-nsh";

const DESCRIPTIONS: Record<string, string> = {
  overview: "Workspace summary and health metrics.",
  activity: "Recent deploys, commits, and audit events.",
  settings: "General configuration and workspace defaults.",
  security: "Access policies, SSO, and audit retention.",
  billing: "Invoices, seat usage, and payment methods.",
};

function App() {
  const value = signal("overview");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <TabList
          value={value()}
          onChange={(next) => value.set(next)}
          hasDivider
          accessibilityLabel="Workspace sections"
        >
          <Tab value="overview" label="Overview" />
          <Tab value="activity" label="Activity" />
          <TabMenu
            label="More"
            options={[
              {
                value: "settings",
                label: "Settings",
                icon: <Icon icon="settings" size="sm" />,
              },
              {
                value: "security",
                label: "Security",
                icon: <Icon icon="shield" size="sm" />,
              },
              {
                value: "billing",
                label: "Billing",
                icon: <Icon icon="document" size="sm" />,
              },
            ]}
          />
        </TabList>

        <Text color="secondary">
          {DESCRIPTIONS[value()] ?? "Select a destination."}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
