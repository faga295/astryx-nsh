import { mount, signal, View } from "nsh";
import {
  ChatComposerTokenElement,
  HStack,
  Icon,
  SegmentedControl,
  SegmentedControlItem,
  Text,
  VStack,
  type ChatComposerToken,
} from "astryx-nsh";

function App() {
  const variant = signal("blue");

  const presetTokens: ChatComposerToken[] = [
    {
      value: "@alex",
      label: <Text size="sm">Alex Chen</Text>,
      variant: "blue",
      icon: <Icon icon="user" size="xsm" />,
    },
    {
      value: "/review",
      label: <Text size="sm">/review</Text>,
      variant: "purple",
      icon: <Icon icon="code" size="xsm" />,
    },
    {
      value: "file:schema.json",
      label: <Text size="sm">schema.json</Text>,
      variant: "green",
      icon: <Icon icon="document" size="xsm" />,
    },
    {
      value: "#pr-153",
      label: <Text size="sm">#pr-153 · Ready</Text>,
      variant: "teal",
      icon: <Icon icon="tag" size="xsm" />,
    },
  ];

  const interactiveToken = (): ChatComposerToken => ({
    value: "@astryx",
    label: <Text size="sm">@astryx</Text>,
    variant: variant() === "neutral" ? undefined : variant(),
    icon: <Icon icon="tag" size="xsm" />,
  });

  return (
    <View class="p-6">
      <VStack gap={4} width={480} maxWidth="100%">
        <VStack gap={2}>
          <Text type="label">Interactive badge variant</Text>
          <SegmentedControl
            label="Token variant"
            value={variant()}
            onChange={(next) => variant.set(next)}
          >
            <SegmentedControlItem value="neutral" label="Neutral" />
            <SegmentedControlItem value="blue" label="Blue" />
            <SegmentedControlItem value="purple" label="Purple" />
            <SegmentedControlItem value="green" label="Green" />
            <SegmentedControlItem value="warning" label="Warning" />
            <SegmentedControlItem value="error" label="Error" />
          </SegmentedControl>
          <HStack gap={2} vAlign="center">
            <ChatComposerTokenElement token={interactiveToken()} />
            <Text type="supporting" color="secondary">
              {`value: "@astryx" · variant: ${variant()}`}
            </Text>
          </HStack>
        </VStack>

        <VStack gap={2}>
          <Text type="label">Preset badge tokens</Text>
          <HStack gap={2} wrap="wrap" vAlign="center">
            {presetTokens.map((token) => (
              <ChatComposerTokenElement token={token} />
            ))}
          </HStack>
        </VStack>
      </VStack>
    </View>
  );
}

mount(App);
