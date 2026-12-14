import { mount, signal, View } from "nsh";
import {
  Button,
  ChatSendButton,
  HStack,
  Icon,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const streaming = signal(false);
  const disabled = signal(false);
  const sentCount = signal(0);
  const lastEvent = signal("Ready — click Send to start streaming");

  const handleSend = () => {
    const next = sentCount() + 1;
    sentCount.set(next);
    streaming.set(true);
    lastEvent.set(`Sent #${next} — streaming reply (Stop stays active)`);
  };

  const handleStop = () => {
    streaming.set(false);
    lastEvent.set("Stopped in-flight reply");
  };

  return (
    <View class="p-6">
      <VStack gap={4} width={440} maxWidth="100%">
        <HStack gap={2} wrap="wrap">
          <Button
            label={streaming() ? "Switch to Send" : "Switch to Stop"}
            variant="secondary"
            size="sm"
            onClick={() => streaming.update((value) => !value)}
          />
          <Button
            label={disabled() ? "Enable send" : "Disable send"}
            variant="ghost"
            size="sm"
            onClick={() => disabled.update((value) => !value)}
          />
        </HStack>

        <HStack gap={4} vAlign="center">
          <HStack gap={2} vAlign="center">
            <ChatSendButton
              size="md"
              isStopShown={streaming()}
              isDisabled={disabled()}
              onSend={handleSend}
              onStop={handleStop}
            />
            <Text type="supporting" color="secondary">
              md
            </Text>
          </HStack>
          <HStack gap={2} vAlign="center">
            <ChatSendButton
              size="sm"
              isStopShown={streaming()}
              isDisabled={disabled()}
              onSend={handleSend}
              onStop={handleStop}
            />
            <Text type="supporting" color="secondary">
              sm
            </Text>
          </HStack>
          <HStack gap={2} vAlign="center">
            <ChatSendButton
              size="md"
              isStopShown={streaming()}
              isDisabled={disabled()}
              sendIcon={<Icon icon="rocket" size="sm" />}
              onSend={handleSend}
              onStop={handleStop}
            />
            <Text type="supporting" color="secondary">
              custom icon
            </Text>
          </HStack>
        </HStack>

        <Text type="supporting" color="secondary">
          {lastEvent()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
