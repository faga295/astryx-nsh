import { mount, View } from "nsh";
import {
  Badge,
  Button,
  Heading,
  HStack,
  Layout,
  LayoutContent,
  LayoutFooter,
  LayoutHeader,
  LayoutPanel,
  List,
  ListItem,
  Section,
  Text,
  ToastViewport,
  useToast,
  VStack,
} from "astryx-nsh";

function LayoutDemo() {
  const showToast = useToast();
  return (
    <View class="p-6">
      <Section padding={4} height={320}>
        <Layout
          height="fill"
          header={
            <LayoutHeader hasDivider>
              <HStack gap={2} vAlign="center">
                <Heading level={4}>Projects</Heading>
                <Badge variant="info" label="3 active" />
              </HStack>
            </LayoutHeader>
          }
          start={
            <LayoutPanel hasDivider width={140}>
              <List>
                <ListItem label="Dashboard" isSelected />
                <ListItem label="Analytics" />
                <ListItem label="Settings" />
              </List>
            </LayoutPanel>
          }
          content={
            <LayoutContent>
              <VStack gap={2}>
                <Heading level={5}>Welcome back</Heading>
                <Text type="body" color="secondary">
                  You have 3 active projects and 2 pending reviews.
                </Text>
              </VStack>
            </LayoutContent>
          }
          footer={
            <LayoutFooter hasDivider>
              <HStack gap={2} hAlign="end">
                <Button
                  label="New Project"
                  variant="primary"
                  onClick={() =>
                    showToast({
                      body: "Demo: a new project would be created here",
                    })
                  }
                />
              </HStack>
            </LayoutFooter>
          }
        />
      </Section>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <LayoutDemo />
    </ToastViewport>
  );
}

mount(App);
