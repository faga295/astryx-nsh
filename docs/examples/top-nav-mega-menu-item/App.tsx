import { mount, signal, View } from "nsh";
import {
  Icon,
  Stack,
  Text,
  TopNav,
  TopNavHeading,
  TopNavMegaMenu,
  TopNavMegaMenuItem,
  VStack,
} from "astryx-nsh";

function App() {
  const selected = signal("None yet");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <Stack width={600} maxWidth="100%">
          <TopNav
            label="Product menu"
            heading={<TopNavHeading heading="Platform" />}
            startContent={
              <TopNavMegaMenu
                label="Capabilities"
                items={
                  <>
                    <TopNavMegaMenuItem
                      title="Deploy"
                      description="Ship builds to production"
                      icon={<Icon icon="rocket" size="md" />}
                      onClick={() => selected.set("Deploy")}
                    />
                    <TopNavMegaMenuItem
                      title="API Explorer"
                      description="Inspect endpoints without closing the menu"
                      icon={<Icon icon="code" size="md" />}
                      hasCloseOnSelect={false}
                      onClick={() => selected.set("API Explorer")}
                    />
                    <TopNavMegaMenuItem
                      title="Security"
                      description="Policies, audit logs, and SSO"
                      icon={<Icon icon="shield" size="md" />}
                      onClick={() => selected.set("Security")}
                    />
                    <TopNavMegaMenuItem
                      title="Documentation"
                      description="Open reference guides"
                      icon={<Icon icon="book" size="md" />}
                      href="#docs"
                    />
                  </>
                }
              />
            }
          />
        </Stack>
        <Text type="supporting">{`Last activated item: ${selected()}`}</Text>
      </VStack>
    </View>
  );
}

mount(App);
