import { mount, signal, View } from "nsh";
import {
  ChatComposer,
  ChatLayout,
  ChatMessage,
  ChatMessageBubble,
  ChatMessageList,
} from "astryx-nsh";

interface Message {
  sender: "user" | "assistant";
  body: string;
}

const INITIAL_MESSAGES: Message[] = [
  { sender: "user", body: "Review the changes in this file" },
  { sender: "assistant", body: "Reading the file now..." },
];

function App() {
  const messages = signal<Message[]>(INITIAL_MESSAGES);

  return (
    <View class="h-80 w-full max-w-md p-6">
      <ChatLayout
        composer={
          <ChatComposer
            placeholder="Ask something..."
            onSubmit={(body) =>
              messages.update((items) => [...items, { sender: "user", body }])
            }
          />
        }
      >
        <ChatMessageList>
          {messages().map((message) => (
            <ChatMessage sender={message.sender}>
              <ChatMessageBubble
                variant={message.sender === "assistant" ? "ghost" : "filled"}
              >
                {message.body}
              </ChatMessageBubble>
            </ChatMessage>
          ))}
        </ChatMessageList>
      </ChatLayout>
    </View>
  );
}

mount(App);
