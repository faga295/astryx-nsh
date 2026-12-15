import { mount, signal, View } from "nsh";
import { Button, CommentPin, Stack, HStack, Text } from "astryx-nsh";

const ADA = { id: "ada", name: "Ada Lovelace" };
const LIN = { id: "lin", name: "Lin Chen" };
const MIRA = { id: "mira", name: "Mira Patel" };
const NOAH = { id: "noah", name: "Noah Kim" };
const SAM = { id: "sam", name: "Sam Ortiz" };

function App() {
  const highlighted = signal(false);
  return (
    <View class="p-6">
      <Stack direction="vertical" gap={5}>
        <Stack direction="vertical" gap={2}>
          <Text type="supporting" color="secondary">
            Single sizes
          </Text>
          <HStack gap={3} vAlign="center" wrap="wrap">
            <CommentPin
              label="Open comment from Ada Lovelace"
              participants={[ADA]}
              size="sm"
              isHighlighted={highlighted()}
              onClick={() => highlighted.set(!highlighted())}
            />
            <CommentPin
              label="Open comment from Ada Lovelace"
              participants={[ADA]}
              size="md"
            />
            <CommentPin
              label="Open comment from Ada Lovelace"
              participants={[ADA]}
              size="lg"
              unreadCount={1}
            />
            <CommentPin
              label="Pending comment anchor"
              participants={[ADA]}
              isDisabled
            />
          </HStack>
        </Stack>
        <Stack direction="vertical" gap={2}>
          <Text type="supporting" color="secondary">
            Grouped threads with unread activity
          </Text>
          <HStack gap={3} vAlign="center" wrap="wrap">
            <CommentPin
              label="Open 4 grouped annotations from Ada and Lin, 2 unread"
              participants={[ADA, LIN]}
              threadCount={4}
              unreadCount={2}
            />
            <CommentPin
              label="Open 6 grouped annotations from Ada, Lin, and others"
              participants={[ADA, LIN, MIRA, NOAH, SAM]}
              threadCount={6}
              unreadCount={0}
              size="md"
            />
          </HStack>
        </Stack>
        <HStack gap={2} vAlign="center">
          <Button
            label={highlighted() ? "Clear highlight" : "Highlight pin"}
            size="sm"
            onClick={() => highlighted.set(!highlighted())}
          />
          <Text>{`Highlighted: ${highlighted()}`}</Text>
        </HStack>
      </Stack>
    </View>
  );
}

mount(App);
