import { mount, signal, View } from "nsh";
import { Badge, Button, Card, HStack, Text, Token, VStack } from "astryx-nsh";

const ALIGNMENTS = ["start", "center", "end"] as const;

function App() {
  const index = signal(0);
  const align = () => ALIGNMENTS[index()];

  return (
    <View class="p-6">
      <Card width={420} maxWidth="100%">
        <VStack gap={4}>
          <HStack gap={2} vAlign="center" hAlign="between">
            <HStack gap={2} vAlign="center">
              <Text type="label">Release tags</Text>
              <Badge label="v2.4" variant="info" />
            </HStack>
            <Button
              label={`Align: ${align()}`}
              size="sm"
              variant="secondary"
              onClick={() => index.set((index() + 1) % ALIGNMENTS.length)}
            />
          </HStack>

          <HStack gap={2} vAlign="center" hAlign={align()} wrap="wrap">
            <Badge label="Stable" variant="success" />
            <Token label="Layout" color="blue" />
            <Token label="Accessible" color="green" />
            <Token label="Responsive" color="purple" />
            <Token label="RTL ready" color="teal" />
            <Button
              label="Reset"
              size="sm"
              variant="ghost"
              onClick={() => index.set(0)}
            />
          </HStack>
        </VStack>
      </Card>
    </View>
  );
}

mount(App);
