import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const sort = signal("updated");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "Sort by" }} menuWidth={220}>
          <DropdownMenuRadioGroup
            label="Sort order"
            value={sort()}
            onChange={(next) => sort.set(next)}
          >
            <DropdownMenuRadioItem value="name" label="Name (A–Z)" />
            <DropdownMenuRadioItem value="updated" label="Last updated" />
            <DropdownMenuRadioItem value="size" label="File size" />
          </DropdownMenuRadioGroup>
        </DropdownMenu>
        <Text type="supporting" color="secondary">
          {`Sorted by: ${sort()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
