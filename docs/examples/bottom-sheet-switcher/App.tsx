import { mount, signal, View } from "nsh";
import {
  BottomSheet,
  Text,
  BottomSheetSwitcher,
  Button,
  Divider,
  Heading,
  Section,
  VStack,
} from "astryx-nsh";

function App() {
  const activeSheet = signal<string | null>(null);

  return (
    <View class="p-6">
      <Button
        label="Start setup"
        onClick={() => activeSheet.set("details")}
      />
      <View class="mt-3">
        <Text>{activeSheet() ?? "closed"}</Text>
      </View>
      <BottomSheetSwitcher
        activeSheet={activeSheet()}
        onActiveSheetChange={(next) => activeSheet.set(next)}
        hasScrim
      >
        <BottomSheet sheetId="details" label="Setup details" height="hug">
          <Section padding={4}>
            <VStack gap={3}>
              <Heading level={3}>Setup details</Heading>
              <Divider />
              <Text>Add the essential information for this setup.</Text>
              <Button
                label="Continue"
                variant="primary"
                onClick={() => activeSheet.set("preferences")}
              />
            </VStack>
          </Section>
        </BottomSheet>
        <BottomSheet sheetId="preferences" label="Choose preferences" height="hug">
          <Section padding={4}>
            <VStack gap={3}>
              <Heading level={3}>Choose preferences</Heading>
              <Divider />
              <Text>Select how this setup should behave.</Text>
              <Button
                label="Back"
                onClick={() => activeSheet.set("details")}
              />
              <Button
                label="Continue"
                variant="primary"
                onClick={() => activeSheet.set("confirm")}
              />
            </VStack>
          </Section>
        </BottomSheet>
        <BottomSheet sheetId="confirm" label="Confirm setup" height="hug">
          <Section padding={4}>
            <VStack gap={3}>
              <Heading level={3}>Confirm setup</Heading>
              <Divider />
              <Text>Everything is ready to save.</Text>
              <Button
                label="Done"
                variant="primary"
                onClick={() => activeSheet.set(null)}
              />
            </VStack>
          </Section>
        </BottomSheet>
      </BottomSheetSwitcher>
    </View>
  );
}

mount(App);
