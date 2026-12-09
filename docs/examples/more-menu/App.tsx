import { mount, View } from "nsh";
import { MoreMenu } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <MoreMenu
      items={[
        { label: "Edit", onClick: () => {} },
        { label: "Duplicate", onClick: () => {} },
        { label: "Delete", onClick: () => {} },
      ]}
    />
  </View>
));
