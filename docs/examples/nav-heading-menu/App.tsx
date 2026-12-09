import { mount, signal, View } from "nsh";
import {
  Icon,
  NavHeadingMenu,
  NavHeadingMenuItem,
  SideNav,
  SideNavHeading,
} from "astryx-nsh";

function App() {
  const heading = signal("Acme Platform");

  return (
    <View class="p-6">
      <View style={{ height: 100 }}>
        <SideNav
          header={
            <SideNavHeading
              heading={heading()}
              icon={<Icon icon="viewColumns" />}
              menu={
                <NavHeadingMenu size="lg">
                  <NavHeadingMenuItem
                    label="Dashboard"
                    onClick={() => heading.set("Dashboard")}
                  />
                  <NavHeadingMenuItem
                    label="Analytics"
                    onClick={() => heading.set("Analytics")}
                  />
                  <NavHeadingMenuItem
                    label="Settings"
                    onClick={() => heading.set("Settings")}
                  />
                </NavHeadingMenu>
              }
            />
          }
        >
          {null}
        </SideNav>
      </View>
    </View>
  );
}

mount(App);
