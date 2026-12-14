import { mount, signal, View } from "nsh";
import {
  Button,
  Heading,
  HStack,
  Layout,
  LayoutContent,
  LayoutFooter,
  Section,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const saved = signal(false);

  return (
    <View class="p-6">
      <Section padding={4} height={240}>
        <Layout
          height="fill"
          content={
            <LayoutContent>
              <VStack gap={2}>
                <Heading level={4}>Publish changes</Heading>
                <Text type="body" color="secondary">
                  {saved()
                    ? "All workspace configuration changes have been saved."
                    : "2 unsaved edits are ready to publish from the pinned footer bar."}
                </Text>
              </VStack>
            </LayoutContent>
          }
          footer={
            <LayoutFooter hasDivider padding={3} label="Form actions">
              <HStack gap={2} vAlign="center" hAlign="between">
                <Text type="supporting" color="secondary">
                  {saved() ? "Saved" : "Draft"}
                </Text>
                <HStack gap={2}>
                  <Button
                    label="Reset"
                    variant="ghost"
                    onClick={() => saved.set(false)}
                  />
                  <Button
                    label="Save changes"
                    variant="primary"
                    onClick={() => saved.set(true)}
                  />
                </HStack>
              </HStack>
            </LayoutFooter>
          }
        />
      </Section>
    </View>
  );
}

mount(App);
