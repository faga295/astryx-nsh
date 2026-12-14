import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  CommandPaletteEmpty,
  CommandPaletteInput,
  CommandPaletteItem,
  CommandPaletteList,
  Divider,
  Text,
  VStack,
} from "astryx-nsh";

const COMMANDS = [
  { id: "deploy", label: "Deploy preview" },
  { id: "logs", label: "View deployment logs" },
  { id: "rollback", label: "Rollback release" },
];

function App() {
  const query = signal("deploy-v9");
  const chosen = signal("");

  const filtered = () => {
    const q = query().trim().toLowerCase();
    return q
      ? COMMANDS.filter((item) => item.label.toLowerCase().includes(q))
      : COMMANDS;
  };

  return (
    <View class="p-6">
      <VStack gap={3} maxWidth={480}>
        <Card padding={2}>
          <CommandPaletteInput
            value={query()}
            onValueChange={(next) => query.set(next)}
            label="Search commands"
            placeholder="Search commands..."
            hasAutoFocus={false}
          />
          <Divider />
          {filtered().length === 0 ? (
            <CommandPaletteEmpty>
              <VStack gap={2} align="center">
                <Text type="supporting" color="secondary">
                  {`No commands match "${query()}"`}
                </Text>
                <Button
                  label="Clear search"
                  variant="secondary"
                  size="sm"
                  onClick={() => query.set("")}
                />
              </VStack>
            </CommandPaletteEmpty>
          ) : (
            <CommandPaletteList label="Matching commands">
              {filtered().map((item) => (
                <CommandPaletteItem
                  value={item.id}
                  isSelected={chosen() === item.id}
                  onSelect={(value) => chosen.set(value)}
                >
                  <Text>{item.label}</Text>
                </CommandPaletteItem>
              ))}
            </CommandPaletteList>
          )}
        </Card>
        {chosen() ? (
          <Text type="supporting" color="secondary">
            {`Selected: ${chosen()}`}
          </Text>
        ) : null}
      </VStack>
    </View>
  );
}

mount(App);
