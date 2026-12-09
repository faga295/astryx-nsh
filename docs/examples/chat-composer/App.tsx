import { mount, signal, View } from "nsh";
import { ChatComposer, Text, VStack } from "astryx-nsh";

function App() {
  const lastSent = signal("");

  return (
    <View class="p-6">
      <VStack gap={2} width={450} maxWidth="100%">
        <ChatComposer
          placeholder="Type a message…"
          onSubmit={(value) => lastSent.set(value)}
        />
        {lastSent() !== "" && (
          <Text size="sm" color="secondary">
            {`Sent: ${lastSent()}`}
          </Text>
        )}
      </VStack>
    </View>
  );
}

mount(App);
