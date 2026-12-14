import { colorScheme, mount, signal, View, type ViewRef } from "nsh";
import {
  BaseTypeahead,
  createStaticSource,
  Icon,
  Text,
  VStack,
  type SearchableItem,
} from "astryx-nsh";

type CommandItem = SearchableItem<{ group: string }>;

const COMMANDS: CommandItem[] = [
  { id: "deploy", label: "Deploy preview", auxiliaryData: { group: "Release" } },
  { id: "logs", label: "Tail runtime logs", auxiliaryData: { group: "Observability" } },
  { id: "theme", label: "Toggle dark theme", auxiliaryData: { group: "Appearance" } },
  { id: "docs", label: "Open API reference", auxiliaryData: { group: "Docs" } },
  { id: "check", label: "Run workspace checks", auxiliaryData: { group: "Quality" } },
];

const commandSource = createStaticSource(COMMANDS, {
  keywords: (item) => [item.id, item.auxiliaryData?.group ?? ""],
});

function App() {
  const selected = signal<CommandItem | null>(null);
  const wrapperRef = signal<ViewRef | null>(null);

  return (
    <View class="p-6">
      <VStack gap={3} width={340}>
        <View
          ref={(node) => wrapperRef.set(node ?? null)}
          class="flex-row items-center gap-2 rounded-lg border px-3"
          style={{
            borderColor: colorScheme() === "dark" ? "#525252" : "#d4d4d4",
          }}
        >
          <Icon icon="search" size="sm" color="secondary" />
          <View class="flex-1 min-w-0">
            <BaseTypeahead
              aria-label="Search commands"
              placeholder="Search commands..."
              style={{
                color: colorScheme() === "dark" ? "#f5f5f5" : "#111111",
              }}
              searchSource={commandSource}
              value={selected()}
              onChange={(item) => selected.set(item)}
              anchorRef={wrapperRef()}
              hasEntriesOnFocus
              debounceMs={0}
            />
          </View>
        </View>
        <Text type="supporting" color="secondary">
          {selected()
            ? `Selected: ${selected()!.label} (${selected()!.id})`
            : "No command selected yet."}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
