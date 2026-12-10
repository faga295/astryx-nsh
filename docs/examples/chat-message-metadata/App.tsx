import { mount, View } from "nsh";
import {
  Button,
  ChatMessage,
  ChatMessageBubble,
  ChatMessageList,
  ChatMessageMetadata,
  HStack,
  Icon,
  Text,
  Timestamp,
  ToastViewport,
  VStack,
  useToast,
} from "astryx-nsh";

const MESSAGE =
  "The canary at 11:42 AM caused a memory spike. Rolled back at 11:58 AM.";

function ChatMessageMetadataDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <VStack maxWidth={600}>
        <ChatMessageList>
          <ChatMessage sender="assistant">
            <ChatMessageBubble
              metadata={
                <ChatMessageMetadata
                  timestamp={
                    <Timestamp value="2026-03-15T14:30:00" format="time" />
                  }
                  status="error"
                  footer={
                    <HStack gap={1}>
                      <Button
                        label="Retry"
                        variant="ghost"
                        size="sm"
                        icon={<Icon icon="redo" size="sm" />}
                        isIconOnly
                        onClick={() =>
                          showToast({
                            body: "Demo: the answer would be generated again here",
                          })
                        }
                      />
                    </HStack>
                  }
                />
              }
            >
              Sorry, something went wrong on my end.
            </ChatMessageBubble>
          </ChatMessage>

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
              No worries — try again with just the last 24 hours of logs.
            </ChatMessageBubble>
          </ChatMessage>

          <ChatMessage sender="assistant">
            <ChatMessageBubble
              metadata={
                <ChatMessageMetadata
                  timestamp={
                    <Timestamp value="2026-03-15T14:32:00" format="time" />
                  }
                  footer={
                    <HStack gap={1} vAlign="center">
                      <Button
                        label="Copy"
                        variant="ghost"
                        size="sm"
                        icon={<Icon icon="copy" size="sm" />}
                        isIconOnly
                        onClick={() => showToast({ body: "Copied" })}
                      />
                      <Button
                        label="Retry"
                        variant="ghost"
                        size="sm"
                        icon={<Icon icon="redo" size="sm" />}
                        isIconOnly
                        onClick={() =>
                          showToast({
                            body: "Demo: the answer would be generated again here",
                          })
                        }
                      />
                      <Button
                        label="Good response"
                        variant="ghost"
                        size="sm"
                        icon={<Icon icon="arrowUp" size="sm" />}
                        isIconOnly
                        onClick={() =>
                          showToast({
                            body: "Demo: your thumbs-up would be sent here",
                          })
                        }
                      />
                      <Button
                        label="Bad response"
                        variant="ghost"
                        size="sm"
                        icon={<Icon icon="arrowDown" size="sm" />}
                        isIconOnly
                        onClick={() =>
                          showToast({
                            body: "Demo: your thumbs-down would be sent here",
                          })
                        }
                      />
                      <Text type="supporting" color="secondary">
                        Claude Opus 4.6
                      </Text>
                    </HStack>
                  }
                />
              }
            >
              {MESSAGE}
            </ChatMessageBubble>
          </ChatMessage>
        </ChatMessageList>
      </VStack>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <ChatMessageMetadataDemo />
    </ToastViewport>
  );
}

mount(App);
