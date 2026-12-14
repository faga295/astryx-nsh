import { mount, signal, View } from "nsh";
import {
  Badge,
  Icon,
  NavHeadingMenu,
  NavHeadingMenuItem,
  NavIcon,
  Stack,
  TopNav,
  TopNavHeading,
  TopNavItem,
} from "astryx-nsh";

const workspaces = [
  { label: "Astryx Studio", description: "Core design workspace", icon: "box" },
  { label: "Data Console", description: "Pipelines & metrics", icon: "chart" },
  { label: "Docs Portal", description: "Component guides", icon: "book" },
] as const;

function App() {
  const workspace = signal<(typeof workspaces)[number]["label"]>("Astryx Studio");
  const selected = signal("Overview");

  return (
    <View class="p-6">
      <Stack width={600} maxWidth="100%">
        <TopNav
          label="Workspace header"
          heading={
            <TopNavHeading
              logo={<NavIcon icon={<Icon icon="box" size="sm" />} />}
              superheading="Acme"
              heading={workspace()}
              subheading="Production"
              headerEndContent={<Badge label="Pro" variant="info" />}
              menu={
                <NavHeadingMenu size="md">
                  {workspaces.map(({ label, description, icon }) => (
                    <NavHeadingMenuItem
                      label={label}
                      description={description}
                      icon={<Icon icon={icon} />}
                      onClick={() => workspace.set(label)}
                    />
                  ))}
                </NavHeadingMenu>
              }
            />
          }
          startContent={
            <>
              <TopNavItem
                label="Overview"
                isSelected={selected() === "Overview"}
                onClick={() => selected.set("Overview")}
              />
              <TopNavItem
                label="Releases"
                isSelected={selected() === "Releases"}
                onClick={() => selected.set("Releases")}
              />
            </>
          }
        />
      </Stack>
    </View>
  );
}

mount(App);
