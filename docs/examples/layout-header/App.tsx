import { mount, signal, View } from "nsh";
import {
  Badge,
  Button,
  Heading,
  HStack,
  Layout,
  LayoutContent,
  LayoutHeader,
  Section,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const hasDivider = signal(true);

  return (
    <View class="p-6">
      <Section padding={4} height={240}>
        <Layout
          height="fill"
          header={
            <LayoutHeader
              hasDivider={hasDivider()}
              padding={3}
              paddingBlockEnd={3}
              label="Workspace header"
            >
              <HStack gap={2} vAlign="center" hAlign="between">
                <HStack gap={2} vAlign="center">
                  <Heading level={4}>Deployments</Heading>
                  <Badge variant="success" label="Healthy" />
                </HStack>
                <Button
                  label={hasDivider() ? "Hide divider" : "Show divider"}
                  size="sm"
                  variant="secondary"
                  onClick={() => hasDivider.set(!hasDivider())}
                />
              </HStack>
            </LayoutHeader>
          }
          content={
            <LayoutContent>
              <VStack gap={2}>
                <Heading level={5}>Pinned header region</Heading>
                <Text type="body" color="secondary">
                  {hasDivider()
                    ? "LayoutHeader draws a bottom divider separating controls from scrolling content."
                    : "The bottom divider is hidden while custom header padding stays intact."}
                </Text>
              </VStack>
            </LayoutContent>
          }
        />
      </Section>
    </View>
  );
}

mount(App);
