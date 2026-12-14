import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  Heading,
  HStack,
  Layout,
  LayoutContent,
  LayoutHeader,
  Section,
  Text,
  VStack,
} from "astryx-nsh";

const ENTRIES = [
  "Deployed build #412 to staging",
  "Merged PR #184: layout region tokens",
  "Updated dark mode contrast checks",
  "Published Astryx NSH docs preview",
  "Verified keyboard focus restoration",
  "Archived completed sprint milestones",
];

function App() {
  const scrollable = signal(true);

  return (
    <View class="p-6">
      <Section padding={4} height={280}>
        <Layout
          height="fill"
          header={
            <LayoutHeader hasDivider>
              <HStack gap={2} vAlign="center" hAlign="between">
                <Heading level={4}>Activity log</Heading>
                <Button
                  label={scrollable() ? "Scroll: On" : "Scroll: Off"}
                  size="sm"
                  variant="secondary"
                  onClick={() => scrollable.set(!scrollable())}
                />
              </HStack>
            </LayoutHeader>
          }
          content={
            <LayoutContent
              padding={4}
              isScrollable={scrollable()}
              label="Activity feed"
            >
              <VStack gap={2}>
                {ENTRIES.map((entry, index) => (
                  <Card padding={3}>
                    <VStack gap={1}>
                      <Text type="label">{`Event ${index + 1}`}</Text>
                      <Text type="body" color="secondary">
                        {entry}
                      </Text>
                    </VStack>
                  </Card>
                ))}
              </VStack>
            </LayoutContent>
          }
        />
      </Section>
    </View>
  );
}

mount(App);
