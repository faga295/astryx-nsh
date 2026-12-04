import { mount, View } from "nsh";
import { Section } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Section padding={4} dividers={["bottom"]}>Workspace</Section>
  <Section variant="muted" paddingInlineStart={6}>Recent files</Section>
</View>);
