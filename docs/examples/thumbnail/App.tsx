import { mount, View } from "nsh";
import { Thumbnail } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Thumbnail label="Report preview" />
  <Thumbnail label="Processing photo" isLoading />
</View>);
