import { mount, signal, View } from "nsh";
import { Badge, Card, Icon, List, ListItem, Stack, Text } from "astryx-nsh";

function App() {
  const selected = signal("notifications");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <Card width={420} maxWidth="100%">
          <List header="Workspace settings" hasDividers>
            <ListItem
              label="Notifications"
              description="Email, desktop, and digest preferences"
              startContent={<Icon icon="notification" size="sm" />}
              endContent={<Badge label="3" variant="info" />}
              isSelected={selected() === "notifications"}
              onClick={() => selected.set("notifications")}
            />
            <ListItem
              label="Security"
              description="Password, passkeys, and active sessions"
              startContent={<Icon icon="shield" size="sm" />}
              endContent={<Badge label="Active" variant="success" />}
              isSelected={selected() === "security"}
              onClick={() => selected.set("security")}
            />
            <ListItem
              label="Members"
              description="Invite teammates and manage workspace roles"
              align="first-line"
              startContent={<Icon icon="users" size="sm" />}
              endContent={<Icon icon="chevronRight" size="sm" />}
              isSelected={selected() === "members"}
              onClick={() => selected.set("members")}
            />
            <ListItem
              label="Billing export"
              description="Requires organization owner permissions"
              startContent={<Icon icon="document" size="sm" />}
              isDisabled
              onClick={() => selected.set("billing")}
            />
          </List>
        </Card>
        <Text type="supporting" color="secondary">
          {`Selected section: ${selected()}`}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
