import { mount, signal, View } from "nsh";
import {
  Button,
  ButtonGroup,
  Card,
  Collapsible,
  CollapsibleGroup,
  HStack,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const mode = signal<"single" | "multiple">("single");
  const openItems = signal<string[]>(["account"]);

  return (
    <View class="p-6">
      <VStack gap={4}>
        <HStack gap={3} vAlign="center" hAlign="between">
          <ButtonGroup label="Selection mode">
            <Button
              label="Single"
              size="sm"
              variant={mode() === "single" ? "primary" : "secondary"}
              onClick={() => {
                mode.set("single");
                openItems.set(openItems().slice(0, 1));
              }}
            />
            <Button
              label="Multiple"
              size="sm"
              variant={mode() === "multiple" ? "primary" : "secondary"}
              onClick={() => mode.set("multiple")}
            />
          </ButtonGroup>
          <Text type="supporting" color="secondary">
            {`${openItems().length} open`}
          </Text>
        </HStack>

        <Card width={420} maxWidth="100%">
          <CollapsibleGroup
            type={mode()}
            hasDividers
            value={mode() === "multiple" ? openItems() : (openItems()[0] ?? "")}
            onChange={(next) =>
              openItems.set(Array.isArray(next) ? next : next ? [next] : [])
            }
          >
            <Collapsible
              value="account"
              trigger={
                <Text type="body" weight="semibold">
                  Account
                </Text>
              }
            >
              <Text type="body" color="secondary">
                Update your profile name, email address, and default workspace
                locale.
              </Text>
            </Collapsible>

            <Collapsible
              value="billing"
              trigger={
                <Text type="body" weight="semibold">
                  Billing
                </Text>
              }
            >
              <Text type="body" color="secondary">
                Manage payment methods, download monthly invoices, and review
                seat usage.
              </Text>
            </Collapsible>

            <Collapsible
              value="security"
              trigger={
                <Text type="body" weight="semibold">
                  Security
                </Text>
              }
            >
              <Text type="body" color="secondary">
                Configure two-factor authentication, hardware keys, and active
                sign-in sessions.
              </Text>
            </Collapsible>
          </CollapsibleGroup>
        </Card>
      </VStack>
    </View>
  );
}

mount(App);
