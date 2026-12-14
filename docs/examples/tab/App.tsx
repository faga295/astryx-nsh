import { mount, signal, View } from "nsh";
import { Badge, Icon, Stack, Tab, TabList, TabPanel, Text } from "astryx-nsh";

function App() {
  const value = signal("overview");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <TabList
          value={value()}
          onChange={(next) => value.set(next)}
          role="tablist"
          hasDivider
          accessibilityLabel="Project views"
        >
          <Tab
            value="overview"
            label="Overview"
            panelId="panel-overview"
            icon={<Icon icon="home" size="sm" />}
          />
          <Tab
            value="saved"
            label="Saved"
            panelId="panel-saved"
            icon={<Icon icon="bookmark" size="sm" />}
            selectedIcon={<Icon icon="bookmarkFilled" size="sm" />}
            endContent={<Badge label="3" variant="info" />}
          />
          <Tab
            value="settings"
            label="Settings"
            panelId="panel-settings"
            icon={<Icon icon="settings" size="sm" />}
            isLabelHidden
          />
          <Tab
            value="archived"
            label="Archived"
            isDisabled
          />
        </TabList>

        {value() === "overview" && (
          <TabPanel id="panel-overview" accessibilityLabel="Overview">
            <Text color="secondary">
              Overview shows recent deployments and workspace activity.
            </Text>
          </TabPanel>
        )}
        {value() === "saved" && (
          <TabPanel id="panel-saved" accessibilityLabel="Saved">
            <Text color="secondary">
              3 saved items pinned for quick access.
            </Text>
          </TabPanel>
        )}
        {value() === "settings" && (
          <TabPanel id="panel-settings" accessibilityLabel="Settings">
            <Text color="secondary">
              Icon-only tabs keep their label as an accessible name.
            </Text>
          </TabPanel>
        )}
      </Stack>
    </View>
  );
}

mount(App);
