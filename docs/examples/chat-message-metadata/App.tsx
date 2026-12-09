import { mount, View } from "nsh";
import {
  ChatMessage,
  ChatMessageBubble,
  ChatMessageList,
  ChatMessageMetadata,
  Timestamp,
} from "astryx-nsh";

mount(() => (
  <View class="w-96 p-6">
    <ChatMessageList>
      <ChatMessage sender="user">
        <ChatMessageBubble
          metadata={
            <ChatMessageMetadata
              timestamp={
                <Timestamp value="2026-03-15T14:31:00" format="time" />
              }
              status="read"
            />
          }
        >
          Try again with just the last 24 hours of logs.
        </ChatMessageBubble>
      </ChatMessage>
    </ChatMessageList>
  </View>
));
