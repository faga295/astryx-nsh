import { mount, signal, View } from "nsh";
import {
  BottomSheet,
  Button,
  CheckboxList,
  CheckboxListItem,
  Divider,
  Heading,
  Section,
  VStack,
} from "astryx-nsh";

function App() {
  const isOpen = signal(false);
  const inStock = signal(false);
  const onSale = signal(false);
  const freeShipping = signal(false);

  return (
    <View class="p-6">
      <Button label="Open sheet" onClick={() => isOpen.set(true)} />
      <BottomSheet
        isOpen={isOpen()}
        onOpenChange={(next) => isOpen.set(next)}
        label="Filters"
      >
        <Section padding={4}>
          <VStack gap={4}>
            <Heading level={3}>Filters</Heading>
            <Divider />
            <CheckboxList label="Filters" isLabelHidden>
              <CheckboxListItem
                label="In stock"
                isChecked={inStock()}
                onCheck={(next) => inStock.set(next)}
              />
              <CheckboxListItem
                label="On sale"
                isChecked={onSale()}
                onCheck={(next) => onSale.set(next)}
              />
              <CheckboxListItem
                label="Free shipping"
                isChecked={freeShipping()}
                onCheck={(next) => freeShipping.set(next)}
              />
            </CheckboxList>
            <Button label="Apply" onClick={() => isOpen.set(false)} />
          </VStack>
        </Section>
      </BottomSheet>
    </View>
  );
}

mount(App);
