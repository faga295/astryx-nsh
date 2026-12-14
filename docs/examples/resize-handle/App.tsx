import { mount, View } from "nsh";
import {
  Button,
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
    defaultSize: 240,
    minSize: 160,
    maxSize: 360,
    collapsible: true,
    snaps: [200, 280],
  });

  return (
    <View class="p-6">
      <Card variant="muted" height={280} width={600} maxWidth="100%">
        <Layout
          height="fill"
          start={
            <>
              <LayoutPanel resizable={sidebar.props} hasDivider={false}>
                <VStack gap={2}>
                  <Heading level={4}>Sidebar</Heading>
                  <Text color="secondary">{`${Math.round(sidebar.size)}px wide`}</Text>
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
                {sidebar.isCollapsed ? (
                  <Button
                    label="Expand sidebar"
                    size="sm"
                    onClick={() => sidebar.expand()}
                  />
                ) : null}
              </VStack>
            </LayoutContent>
          }
        />
      </Card>
    </View>
  );
}

mount(App);
