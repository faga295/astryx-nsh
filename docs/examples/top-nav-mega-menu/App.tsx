import { mount, signal, Text, View } from "nsh";
import { TopNav, TopNavMegaMenu, TopNavMegaMenuFeaturedCard, TopNavMegaMenuItem } from "astryx-nsh";

function App() {
  const picked = signal("None");
  return <View class="gap-3 p-6">
    <TopNav>
      <TopNavMegaMenu
        label="Products"
        items={
          <View class="gap-2">
            <TopNavMegaMenuItem title="Design Tokens" description="Colors and spacing" onClick={() => picked.set("Design Tokens")} />
            <TopNavMegaMenuItem title="Native Shell" description="Cross-platform runtime" onClick={() => picked.set("Native Shell")} />
          </View>
        }
        featured={
          <TopNavMegaMenuFeaturedCard title="What's new" description="Explore the latest Astryx release." />
        }
      />
    </TopNav>
    <Text>{"Picked: " + picked()}</Text>
  </View>;
}

mount(App);
