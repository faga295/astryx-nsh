import { mount, View } from "nsh";
import { Avatar, ChatMessage, ChatMessageBubble, Stack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack width={480}>
      <ChatMessage
        sender="assistant"
        avatar={<Avatar name="Astra" size="sm" />}
      >
        <ChatMessageBubble>
          Here is the summary you asked for.
        </ChatMessageBubble>
      </ChatMessage>
    </Stack>
  </View>
));
