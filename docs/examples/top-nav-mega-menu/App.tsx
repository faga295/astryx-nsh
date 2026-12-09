import { mount, View } from "nsh";
import { TopNav, TopNavMegaMenu, TopNavMegaMenuItem } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <TopNav>
      <TopNavMegaMenu
        label="Products"
        items={
          <>
            <TopNavMegaMenuItem
              title="Analytics"
              description="Usage metrics"
              href="#"
            />
            <TopNavMegaMenuItem
              title="Automation"
              description="Workflows"
              href="#"
            />
          </>
        }
      />
    </TopNav>
  </View>
));
