import { mount, signal, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  Drawer,
  DrawerHeader,
  HStack,
  Layout,
  LayoutContent,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const drawerOpen = signal(false);
  const status = signal("Click the header close button or open the live drawer.");

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={420}>
        <Card padding={4}>
          <VStack gap={3}>
            <DrawerHeader
              title="Inspector"
              subtitle="Layer tokens and spacing"
              endContent={<Badge label="Beta" variant="info" />}
              hasDivider
              onOpenChange={() =>
                status.set("Close requested from header preview")
              }
            />
            <Text type="body">
              DrawerHeader aligns the title, subtitle, trailing badges, and
              close button at the top of a Drawer.
            </Text>
          </VStack>
        </Card>
        <HStack gap={2} vAlign="center">
          <Button
            label="Open in Drawer"
            size="sm"
            onClick={() => drawerOpen.set(true)}
          />
          <Text type="supporting" color="secondary">
            {status()}
          </Text>
        </HStack>
        <Drawer
          isOpen={drawerOpen()}
          onOpenChange={(next) => drawerOpen.set(next)}
          label="Inspector"
          width={360}
        >
          <Layout
            header={
              <DrawerHeader
                title="Inspector"
                subtitle="Layer tokens and spacing"
                endContent={<Badge label="Beta" variant="info" />}
                hasDivider
                onOpenChange={(next) => drawerOpen.set(next)}
              />
            }
            content={
              <LayoutContent>
                <Text type="body">
                  Close with Escape, the scrim, or the DrawerHeader close button.
                </Text>
              </LayoutContent>
            }
          />
        </Drawer>
      </VStack>
    </View>
  );
}

mount(App);
