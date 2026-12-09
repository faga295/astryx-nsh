import { mount, View } from "nsh";
import { TopNav, TopNavMenu } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <TopNav>
      <TopNavMenu
        label="Products"
        items={[
          {
            title: "Analytics",
            description: "Usage metrics and trends",
            href: "#",
          },
          {
            title: "Automation",
            description: "Workflows and rules",
            href: "#",
          },
          { title: "Billing", href: "#" },
        ]}
      />
    </TopNav>
  </View>
));
