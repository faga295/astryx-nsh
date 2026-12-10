import { mount, signal, View } from "nsh";
import {
  Card,
  Heading,
  Layout,
  LayoutContent,
  LayoutPanel,
  ResizeHandle,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const width = signal(200);
  const cardWidth = signal(600);

  return (
    <View class="p-6">
      <Card
        variant="muted"
        height={280}
        width={600}
        maxWidth="100%"
        onLayout={(e) => {
          if (e.bounds.size.width > 0) {
            cardWidth.set(e.bounds.size.width);
          }
        }}
      >
        <Layout
          height="fill"
          start={
            <>
              <LayoutPanel width={width()} hasDivider={false}>
                <VStack gap={2}>
                  <Heading level={4}>Sidebar</Heading>
                  <Text color="secondary">{`${Math.round(width())}px wide`}</Text>
                </VStack>
              </LayoutPanel>
              <ResizeHandle
                direction="horizontal"
                hasDivider
                size={width()}
                minSize={120}
                maxSize={Math.round(cardWidth() * 0.66)}
                onResize={({ size }) => width.set(size)}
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
