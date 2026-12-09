import { mount, View } from "nsh";
import { TopNavMegaMenuFeaturedCard } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <TopNavMegaMenuFeaturedCard
      title="Introducing v2.0"
      description="Our biggest release yet with new components, faster builds, and a refreshed design language."
      linkLabel="Explore the release"
      linkHref="#release"
    />
  </View>
));
