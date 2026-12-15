import { mount, View } from "nsh";
import {
  Card,
  Heading,
  Layout,
  LayoutContent,
  LayoutPanel,
  ResizeHandle,
  Text,
  useResizable,
  VStack,
} from "astryx-nsh";

function App() {
  const sidebar = useResizable({
    defaultSize: 200,
    minSize: 120,
    maxSize: 396,
    collapsible: true,
  });

  return (
    <View class="p-6">
      <Card height={280} width={600} maxWidth="100%">
        <Layout
          height="fill"
          start={
            <>
              <LayoutPanel resizable={sidebar.props} hasDivider={false}>
                <VStack gap={2}>
                  <Heading level={4}>Sidebar</Heading>
                  <Text color="secondary">
                    {sidebar.isCollapsed
                      ? "Collapsed"
                      : `${Math.round(sidebar.size)}px wide`}
                  </Text>
                </VStack>
              </LayoutPanel>
              <ResizeHandle
                direction="horizontal"
                hasDivider
                resizable={sidebar.props}
                label="Resize sidebar"
              />
            </>
          }
          content={
            <LayoutContent>
              <VStack gap={2}>
                <Heading level={4}>Content</Heading>
                <Text color="secondary">
                  Drag the handle to resize the sidebar.
                </Text>
              </VStack>
            </LayoutContent>
          }
        />
      </Card>
    </View>
  );
}

mount(App);
