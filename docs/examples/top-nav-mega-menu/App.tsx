import { mount, View } from "nsh";
import {
  Icon,
  Stack,
  TopNav,
  TopNavHeading,
  TopNavItem,
  TopNavMegaMenu,
  TopNavMegaMenuFeaturedCard,
  TopNavMegaMenuItem,
} from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack width={600} maxWidth="100%">
      <TopNav
        label="Mega menu demo"
        heading={<TopNavHeading heading="DevTools" />}
        startContent={
          <>
            <TopNavItem label="Overview" href="#" isSelected />
            <TopNavMegaMenu
              label="Products"
              items={
                <>
                  <TopNavMegaMenuItem
                    title="Deploy"
                    description="Ship to production in seconds"
                    icon={<Icon icon="rocket" size="md" />}
                    href="#deploy"
                  />
                  <TopNavMegaMenuItem
                    title="Documentation"
                    description="Guides, references, and tutorials"
                    icon={<Icon icon="book" size="md" />}
                    href="#docs"
                  />
                  <TopNavMegaMenuItem
                    title="API"
                    description="Programmatic access to all features"
                    icon={<Icon icon="code" size="md" />}
                    href="#api"
                  />
                  <TopNavMegaMenuItem
                    title="Security"
                    description="Enterprise-grade protection"
                    icon={<Icon icon="shield" size="md" />}
                    href="#security"
                  />
                </>
              }
              featured={
                <TopNavMegaMenuFeaturedCard
                  title="What's New"
                  description="Check out our latest features and improvements in the Q2 release."
                  linkLabel="Read the changelog"
                  linkHref="#changelog"
                />
              }
            />
          </>
        }
        endContent={<Icon icon="search" size="md" />}
      />
    </Stack>
  </View>
));
