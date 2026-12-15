import { mount, signal, View } from "nsh";
import { Card, List, ListItem, Stack, Text, createSwipe } from "astryx-nsh";

function App() {
  const result = signal("No swipe action yet");

  const mailSwipe = createSwipe({
    leading: [
      {
        id: "archive",
        label: "Archive",
        variant: "accent",
        onActivate: ({ id, itemKey }) => {
          result.set(`${id} for ${itemKey}`);
        },
      },
    ],
    trailing: [
      {
        id: "delete",
        label: "Delete",
        variant: "destructive",
        hasRemoval: true,
        onActivate: ({ id, itemKey }) => {
          result.set(`${id} for ${itemKey}`);
        },
      },
    ],
    swipeBehavior: "reveal",
  });

  const commitSwipe = createSwipe({
    trailing: [
      {
        id: "remove",
        label: "Remove",
        variant: "destructive",
        onActivate: ({ id, itemKey }) => {
          result.set(`${id} for ${itemKey}`);
        },
      },
    ],
    swipeBehavior: "commit",
  });

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width={420}>
        <Text type="supporting" color="secondary">
          Swipe a row sideways. Reveal actions are tappable; a commit swipe
          fires its single trailing action.
        </Text>
        <Card padding={0}>
          <List header="Inbox messages" hasDividers>
            <ListItem
              label="Inbox"
              description="Drag sideways to reveal actions"
              itemKey="inbox"
              swipe={mailSwipe}
            />
            <ListItem
              label="Drafts"
              description="Reveal or commit actions by row"
              itemKey="drafts"
              swipe={mailSwipe}
            />
          </List>
        </Card>
        <Card padding={0}>
          <List header="Commit swipe example" hasDividers>
            <ListItem
              label="Notification"
              description="Full swipe removes"
              itemKey="notif"
              swipe={commitSwipe}
            />
          </List>
        </Card>
        <Text type="body">
          {`Result: ${result()}`}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
