import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const density = signal("comfortable");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "Density" }} menuWidth={260}>
          <DropdownMenuRadioGroup
            label="Row density"
            value={density()}
            hasCloseOnSelect={false}
            onChange={(next) => density.set(next)}
          >
            <DropdownMenuRadioItem
              value="compact"
              label="Compact"
              description="Tighter vertical spacing"
              endContent="32px"
            />
            <DropdownMenuRadioItem
              value="comfortable"
              label="Comfortable"
              description="Balanced default row height"
              endContent="44px"
            />
            <DropdownMenuRadioItem
              value="spacious"
              label="Spacious"
              description="Extra breathing room"
              endContent="56px"
            />
            <DropdownMenuRadioItem
              value="custom"
              label="Custom"
              description="Managed by workspace policy"
              isDisabled
            />
          </DropdownMenuRadioGroup>
        </DropdownMenu>
        <Text type="supporting" color="secondary">
          {`Active density: ${density()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
