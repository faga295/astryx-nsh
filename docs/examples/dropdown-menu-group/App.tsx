import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuDivider,
  DropdownMenuGroup,
  DropdownMenuItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const selected = signal("Open Workspace to browse grouped actions");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "Workspace" }} menuWidth={220}>
          <DropdownMenuGroup title="Navigation">
            <DropdownMenuItem
              label="Dashboard"
              icon="home"
              onClick={() => selected.set("Selected: Dashboard")}
            />
            <DropdownMenuItem
              label="Analytics"
              icon="chart"
              onClick={() => selected.set("Selected: Analytics")}
            />
          </DropdownMenuGroup>
          <DropdownMenuDivider />
          <DropdownMenuGroup title="Settings">
            <DropdownMenuItem
              label="Members"
              icon="users"
              onClick={() => selected.set("Selected: Members")}
            />
            <DropdownMenuItem
              label="Preferences"
              icon="settings"
              onClick={() => selected.set("Selected: Preferences")}
            />
          </DropdownMenuGroup>
        </DropdownMenu>
        <Text type="supporting" color="secondary">
          {selected()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
