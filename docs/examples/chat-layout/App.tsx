import { mount, signal } from "nsh";
import { ChatComposer, ChatLayout, ChatMessage, ChatMessageBubble, ChatMessageList,
  ChatSystemMessage, ChatToolCalls } from "astryx-nsh";

function App() {
  const messages = signal<string[]>([]);
  return (
    <ChatLayout composer={<ChatComposer onSubmit={value => messages.update(items => [...items, value])} />}>
      <ChatMessageList emptyState="Send a message to start the conversation">
        {messages().flatMap(message => [
          <ChatMessage sender="user"><ChatMessageBubble>{message}</ChatMessageBubble></ChatMessage>,
          <ChatMessage sender="assistant" name="Assistant">
            <ChatMessageBubble>README reviewed.</ChatMessageBubble>
            <ChatToolCalls calls={[{name: "Read file", target: "README.md", status: "complete", resultDetail: "Found setup instructions."}]} />
          </ChatMessage>,
          <ChatSystemMessage>Turn complete</ChatSystemMessage>,
        ])}
      </ChatMessageList>
    </ChatLayout>
  );
}
mount(App);
