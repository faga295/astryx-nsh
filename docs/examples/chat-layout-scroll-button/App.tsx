import { mount, signal, View } from "nsh";
import {
  Button,
  ChatLayoutScrollButton,
  HStack,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const visible = signal(true);
  const unread = signal(0);
  const status = signal("Scrolled up — click the button to return to bottom");

  const label = () => {
    const count = unread();
    if (count === 0) return undefined;
    return count === 1 ? "1 new message" : `${count} new messages`;
  };

  return (
    <View class="p-6">
      <VStack gap={4} width={440} maxWidth="100%">
        <HStack gap={2} wrap="wrap">
          <Button
            label="Scroll up"
            variant="secondary"
            size="sm"
            onClick={() => {
              visible.set(true);
              status.set("Scrolled up — compact icon button visible");
            }}
          />
          <Button
            label="Add unread"
            variant="secondary"
            size="sm"
            onClick={() => {
              visible.set(true);
              unread.update((count) => count + 1);
              status.set("New messages arrived below the fold");
            }}
          />
          <Button
            label="Hide"
            variant="ghost"
            size="sm"
            onClick={() => {
              visible.set(false);
              unread.set(0);
              status.set("At bottom — button hidden and out of tab order");
            }}
          />
        </HStack>

        <View class="rounded-lg border p-4">
          <ChatLayoutScrollButton
            isVisible={visible()}
            label={label()}
            onClick={() => {
              visible.set(false);
              unread.set(0);
              status.set("Jumped to the latest message");
            }}
          />
        </View>

        <Text type="supporting" color="secondary">
          {status()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
