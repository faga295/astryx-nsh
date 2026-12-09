import { mount, View } from "nsh";
import { Divider, Stack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack gap={4} width={500} maxWidth="100%">
      <Divider variant="subtle" />
      <Divider variant="strong" />
      <Divider label="or" />
    </Stack>
  </View>
));
