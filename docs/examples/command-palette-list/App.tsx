import { mount, signal, View } from "nsh";
import {
  Card,
  CommandPaletteItem,
  CommandPaletteList,
  Text,
  VStack,
} from "astryx-nsh";

const ACTIONS = [
  { id: "dashboard", label: "Open Dashboard" },
  { id: "analytics", label: "View Analytics" },
  { id: "team", label: "Manage Team" },
  { id: "billing", label: "Billing & Invoices" },
  { id: "docs", label: "Read Documentation" },
];

function App() {
  const active = signal("dashboard");

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={480}>
        <Card padding={2}>
          <CommandPaletteList label="Quick navigation">
            {ACTIONS.map((action) => (
              <CommandPaletteItem
                value={action.id}
                isSelected={active() === action.id}
                onSelect={(value) => active.set(value)}
              >
                <Text>{action.label}</Text>
              </CommandPaletteItem>
            ))}
          </CommandPaletteList>
        </Card>
        <Text type="supporting" color="secondary">
          {`Active selection: ${active()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
