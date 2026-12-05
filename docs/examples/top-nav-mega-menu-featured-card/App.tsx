import { mount, View } from "nsh";
import { TopNavMegaMenuFeaturedCard } from "astryx-nsh";

mount(() => <View class="w-64 p-6">
  <TopNavMegaMenuFeaturedCard
    title="What's new in 0.8"
    description="Unified components for desktop and web."
    linkLabel="Read notes"
    linkHref="https://astryx.atmeta.com"
  />
</View>);
