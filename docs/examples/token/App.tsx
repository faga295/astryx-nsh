import { mount, View } from "nsh";
import { Token } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Token color="teal" label="Design" />
  <Token label="Review" href="https://example.org/review" />
</View>);
