import { mount, signal, View } from "nsh";
import {
  Card,
  ChatMessage,
  ChatMessageBubble,
  ChatMessageList,
  ChatMessageMetadata,
  SegmentedControl,
  SegmentedControlItem,
  Text,
  Timestamp,
  VStack,
  type ChatMessageBubbleVariant,
} from "astryx-nsh";

function App() {
  const variant = signal<ChatMessageBubbleVariant>("filled");

  return (
    <View class="p-6">
      <VStack gap={4} width={540} maxWidth="100%">
        <SegmentedControl
          label="Assistant bubble variant"
          value={variant()}
          onChange={(next) => variant.set(next as ChatMessageBubbleVariant)}
        >
          <SegmentedControlItem value="filled" label="Filled" />
          <SegmentedControlItem value="ghost" label="Ghost" />
        </SegmentedControl>

        <ChatMessageList>
          <ChatMessage sender="user">
            <ChatMessageBubble
              group="first"
              name={
                <Text type="supporting" color="secondary">
                  Alex
                </Text>
              }
            >
              I grouped these three follow-up messages into a single turn.
            </ChatMessageBubble>
            <ChatMessageBubble group="middle">
              Middle bubbles tighten both corners on the sender edge.
            </ChatMessageBubble>
            <ChatMessageBubble
              group="last"
              metadata={
                <ChatMessageMetadata
                  timestamp={
                    <Timestamp value="2026-04-28T14:30:00" format="time" />
                  }
                  status="read"
                />
              }
            >
              Metadata aligns cleanly beneath the last bubble.
            </ChatMessageBubble>
          </ChatMessage>

          <ChatMessage sender="assistant">
            <ChatMessageBubble
              variant={variant()}
              name={
                <Text type="supporting" color="secondary">
                  Assistant
                </Text>
              }
              metadata={
                <ChatMessageMetadata
                  timestamp={
                    <Timestamp value="2026-04-28T14:31:00" format="time" />
                  }
                />
              }
            >
              Toggle between filled and ghost above. Ghost removes the surface
              fill while keeping horizontal padding aligned.
            </ChatMessageBubble>
            <ChatMessageBubble variant="ghost" width="100%">
              <Card>
                <VStack gap={1}>
                  <Text type="label">Full-width ghost bubble</Text>
                  <Text type="supporting" color="secondary">
                    Setting width="100%" replaces the default 80% / 280px cap so
                    rich cards can span the full message column.
                  </Text>
                </VStack>
              </Card>
            </ChatMessageBubble>
          </ChatMessage>
        </ChatMessageList>
      </VStack>
    </View>
  );
}

mount(App);
