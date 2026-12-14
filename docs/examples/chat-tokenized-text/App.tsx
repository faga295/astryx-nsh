import { mount, signal, View } from "nsh";
import {
  Button,
  ChatMessage,
  ChatMessageBubble,
  ChatMessageList,
  ChatTokenizedText,
  HStack,
  Icon,
  Text,
  VStack,
  type ChatComposerToken,
} from "astryx-nsh";

const INITIAL_MESSAGE =
  "/review @alex please check #release-2.4 before we ship.";

function App() {
  const message = signal(INITIAL_MESSAGE);

  const tokens: ChatComposerToken[] = [
    {
      value: "@alex",
      label: "Alex Chen",
      variant: "blue",
      icon: <Icon icon="user" size="xsm" />,
    },
    {
      value: "/review",
      label: "/review",
      variant: "purple",
      icon: <Icon icon="code" size="xsm" />,
    },
    {
      value: "#release-2.4",
      label: "Release 2.4",
      variant: "teal",
      icon: <Icon icon="tag" size="xsm" />,
    },
  ];

  const append = (snippet: string) => {
    message.update((current) =>
      current === "" ? snippet : `${current} ${snippet}`,
    );
  };

  return (
    <View class="p-6">
      <VStack gap={3} width={520} maxWidth="100%">
        <HStack gap={2} wrap="wrap">
          <Button
            label="+ @alex"
            variant="secondary"
            size="sm"
            onClick={() => append("@alex")}
          />
          <Button
            label="+ /review"
            variant="secondary"
            size="sm"
            onClick={() => append("/review")}
          />
          <Button
            label="+ #release-2.4"
            variant="secondary"
            size="sm"
            onClick={() => append("#release-2.4")}
          />
          <Button
            label="Plain text"
            variant="ghost"
            size="sm"
            onClick={() =>
              message.set("Plain message with no matching tokens renders as-is.")
            }
          />
          <Button
            label="Reset"
            variant="ghost"
            size="sm"
            onClick={() => message.set(INITIAL_MESSAGE)}
          />
        </HStack>

        <ChatMessageList>
          <ChatMessage sender="user">
            <ChatMessageBubble>
              <ChatTokenizedText tokens={tokens}>{message()}</ChatTokenizedText>
            </ChatMessageBubble>
          </ChatMessage>
        </ChatMessageList>

        <Text type="supporting" color="secondary">
          {`Serialized text: ${message()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
