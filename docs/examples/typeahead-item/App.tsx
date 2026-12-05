import { mount, View } from "nsh";
import { TypeaheadItem } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <TypeaheadItem item={{id: "acme", label: "Acme"}} description="Workspace" />
</View>);
