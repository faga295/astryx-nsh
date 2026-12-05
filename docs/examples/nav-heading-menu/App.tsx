import { mount, signal, Text, View } from "nsh";
import {
  NavHeadingMenu,
  NavHeadingMenuItem,
  NavIcon,
  TopNav,
  TopNavHeading,
} from "astryx-nsh";

function App() {
  const workspace = signal("Studio");

  return (
    <View class="gap-4 p-6">
      <TopNav
        heading={
          <TopNavHeading
            logo={<NavIcon icon="viewColumns" />}
            heading={workspace()}
            subheading="Switch workspace"
            menu={
              <NavHeadingMenu size="md">
                <NavHeadingMenuItem
                  label="Studio"
                  icon="viewColumns"
                  description="Design system & docs"
                  onClick={() => workspace.set("Studio")}
                />
                <NavHeadingMenuItem
                  label="Analytics"
                  icon="search"
                  description="Usage & telemetry"
                  onClick={() => workspace.set("Analytics")}
                />
                <NavHeadingMenuItem
                  label="Admin"
                  icon="wrench"
                  description="Requires organization role"
                  isDisabled
                />
              </NavHeadingMenu>
            }
          />
        }
      />
      <Text>{"Workspace: " + workspace()}</Text>
    </View>
  );
}

mount(App);
