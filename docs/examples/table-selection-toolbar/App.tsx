import { mount, signal, View } from "nsh";
import {
  Button,
  HStack,
  Section,
  TableSelectionToolbar,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const count = signal(3);
  return (
    <View class="p-6">
      <Section
        variant="section"
        padding={4}
        dividers={["top", "bottom", "start", "end"]}
      >
        <VStack gap={3}>
          <TableSelectionToolbar
            dividers={["bottom"]}
            selection={{
              selectedCount: count(),
              hasSelection: count() > 0,
              clearSelection: () => count.set(0),
            }}
            startContent={
              <Button
                label="Archive"
                variant="ghost"
                onClick={() => count.set(0)}
              />
            }
          />
          <HStack gap={3} vAlign="center" hAlign="between">
            <Text type="supporting" color="secondary">
              {count() > 0
                ? `${count()} table rows selected.`
                : "No rows selected."}
            </Text>
            {() =>
              count() === 0 ? (
                <Button label="Select 3 rows" onClick={() => count.set(3)} />
              ) : null
            }
          </HStack>
        </VStack>
      </Section>
    </View>
  );
}

mount(App);
