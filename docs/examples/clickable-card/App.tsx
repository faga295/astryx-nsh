import { mount, View } from "nsh";
import { ClickableCard } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <ClickableCard label="Read the release notes" href="https://example.org/releases">Release notes</ClickableCard>
</View>);
