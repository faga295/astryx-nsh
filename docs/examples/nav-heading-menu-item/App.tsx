import { mount, signal, View } from "nsh";
import {
  Icon,
  NavHeadingMenu,
  NavHeadingMenuItem,
  Stack,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const selected = signal("Overview");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <Stack width={280} maxWidth="100%">
          <NavHeadingMenu size="md">
            <NavHeadingMenuItem
              label="Overview"
              description="Workspace summary and status"
              icon={<Icon icon="home" />}
              onClick={() => selected.set("Overview")}
            />
            <NavHeadingMenuItem
              label="Analytics"
              description="Usage trends and reports"
              icon={<Icon icon="chart" />}
              onClick={() => selected.set("Analytics")}
            />
            <NavHeadingMenuItem
              label="Documentation"
              description="API reference and guides"
              icon={<Icon icon="book" />}
              href="#docs"
              onClick={(event) => {
                event.preventDefault();
                selected.set("Documentation");
              }}
            />
            <NavHeadingMenuItem
              label="Admin Console"
              description="Requires organization owner role"
              icon={<Icon icon="shield" />}
              isDisabled
            />
          </NavHeadingMenu>
        </Stack>
        <Text type="supporting">{`Selected: ${selected()}`}</Text>
      </VStack>
    </View>
  );
}

mount(App);
