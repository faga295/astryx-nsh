import { mount, View } from "nsh";
import { FormLayout, TextInput } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <FormLayout direction="horizontal-labels" defaultOptionality="required">
    <TextInput label="Name" value="" />
    <TextInput label="Nickname" value="" isOptional />
  </FormLayout>
</View>);
