import { mount, View } from "nsh";
import { Avatar, TypeaheadItem } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <TypeaheadItem
      item={{ id: "1", label: "Alice Johnson" }}
      icon={<Avatar name="Alice Johnson" size="md" />}
      description="Engineer"
    />
  </View>
));
