import { mount, signal, View } from "nsh";
import {
  Button,
  ChatMessage,
  ChatMessageBubble,
  ChatMessageList,
  EmptyState,
  HStack,
  SegmentedControl,
  SegmentedControlItem,
  Text,
  VStack,
  type ChatDensity,
  type ChatListAlign,
} from "astryx-nsh";

interface Turn {
  sender: "user" | "assistant";
  body: string;
}

const INITIAL_TURNS: Turn[] = [
  { sender: "user", body: "Can you summarize the Q2 report?" },
  {
    sender: "assistant",
    body: "Revenue grew 12% quarter over quarter while churn stayed flat.",
  },
];

function App() {
  const density = signal<ChatDensity>("balanced");
  const align = signal<ChatListAlign>("bottom");
  const streaming = signal(false);
  const turns = signal<Turn[]>(INITIAL_TURNS);

  return (
    <View class="p-6">
      <VStack gap={3} width={520} maxWidth="100%">
        <HStack gap={2} wrap="wrap" vAlign="center">
          <SegmentedControl
            label="List density"
            value={density()}
            onChange={(next) => density.set(next as ChatDensity)}
          >
            <SegmentedControlItem value="compact" label="Compact" />
            <SegmentedControlItem value="balanced" label="Balanced" />
            <SegmentedControlItem value="spacious" label="Spacious" />
          </SegmentedControl>
          <SegmentedControl
            label="Vertical alignment"
            value={align()}
            onChange={(next) => align.set(next as ChatListAlign)}
          >
            <SegmentedControlItem value="bottom" label="Bottom" />
            <SegmentedControlItem value="top" label="Top" />
          </SegmentedControl>
        </HStack>

        <HStack gap={2} wrap="wrap">
          <Button
            label={turns().length === 0 ? "Restore messages" : "Clear list"}
            variant="secondary"
            size="sm"
            onClick={() =>
              turns.set(turns().length === 0 ? INITIAL_TURNS : [])
            }
          />
          <Button
            label={streaming() ? "Stop streaming" : "Simulate streaming"}
            variant="ghost"
            size="sm"
            onClick={() => streaming.update((value) => !value)}
          />
        </HStack>

        <View class="flex h-64 flex-col overflow-hidden rounded-lg border">
          <ChatMessageList
            density={density()}
            align={align()}
            isStreaming={streaming()}
            emptyState={
              <EmptyState
                title="No messages yet"
                description="Restore messages to preview density and alignment."
                isCompact
              />
            }
          >
            {turns().map((turn) => (
              <ChatMessage sender={turn.sender}>
                <ChatMessageBubble
                  variant={turn.sender === "assistant" ? "ghost" : "filled"}
                >
                  {turn.body}
                </ChatMessageBubble>
              </ChatMessage>
            ))}
          </ChatMessageList>
        </View>

        <Text type="supporting" color="secondary">
          {`density: ${density()} · align: ${align()} · ${streaming() ? "busy (streaming)" : "idle"}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
