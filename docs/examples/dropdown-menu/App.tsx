import { mount, View } from "nsh";
import { DropdownMenu } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <DropdownMenu
      button={{ label: "Actions" }}
      items={[
        { label: "Edit", onClick: () => {} },
        { label: "Duplicate", onClick: () => {} },
        { label: "Delete", onClick: () => {} },
      ]}
    />
  </View>
));
