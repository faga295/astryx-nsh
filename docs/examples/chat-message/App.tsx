import { mount, signal, View } from "nsh";
import { Button, ChatMessage, ChatMessageBubble, ChatMessageMetadata } from "astryx-nsh";
function App() {
  const read = signal(false);
  return <View class="gap-3 p-4">
    <ChatMessage sender="user" name="Alex" avatar="A"
      metadata={<ChatMessageMetadata timestamp="09:42" status={read() ? "read" : "delivered"} />}>
      <ChatMessageBubble group="first">Here is the report.</ChatMessageBubble>
      <ChatMessageBubble group="last">Can you review it?</ChatMessageBubble>
    </ChatMessage>
    <Button label="Mark as read" onClick={() => read.set(true)} />
  </View>;
}
mount(App);
