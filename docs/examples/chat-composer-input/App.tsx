import { mount, signal, View } from "nsh";
import {
  Button,
  ChatComposer,
  ChatComposerInput,
  HStack,
  Text,
  VStack,
  type ChatComposerInputHandle,
  type ChatComposerTrigger,
  type ChatComposerTriggerItem,
} from "astryx-nsh";

const PEOPLE: ChatComposerTriggerItem[] = [
  { id: "alex", label: "Alex Chen" },
  { id: "maya", label: "Maya Patel" },
  { id: "sam", label: "Sam Taylor" },
];

const COMMANDS: ChatComposerTriggerItem[] = [
  { id: "review", label: "/review" },
  { id: "summarize", label: "/summarize" },
];

const TRIGGERS: ChatComposerTrigger[] = [
  {
    character: "@",
    menuLabel: "People",
    hasMultiWordQuery: true,
    emptySearchText: "No matching teammates",
    searchSource: {
      bootstrap: () => PEOPLE,
      search: (query) =>
        PEOPLE.filter((person) =>
          person.label.toLowerCase().includes(query.toLowerCase()),
        ),
    },
    onSelect: (item) => ({
      value: `@${item.id}`,
      label: item.label,
      variant: "blue",
    }),
  },
  {
    character: "/",
    menuLabel: "Commands",
    emptySearchText: "No matching commands",
    searchSource: {
      bootstrap: () => COMMANDS,
      search: (query) =>
        COMMANDS.filter((command) =>
          command.label.toLowerCase().includes(query.toLowerCase()),
        ),
    },
    onSelect: (item) => ({
      value: item.label,
      label: item.label,
      variant: "purple",
    }),
  },
];

function App() {
  const draft = signal("");
  const lastSent = signal("");
  const editorRef: { current: ChatComposerInputHandle | null } = {
    current: null,
  };

  return (
    <View class="p-6">
      <VStack gap={3} width={480} maxWidth="100%">
        <HStack gap={2} wrap="wrap">
          <Button
            label="Insert @alex"
            variant="secondary"
            size="sm"
            onClick={() => {
              editorRef.current?.insertToken({
                value: "@alex",
                label: "Alex Chen",
                variant: "blue",
              });
              editorRef.current?.focus();
            }}
          />
          <Button
            label="Insert /review"
            variant="secondary"
            size="sm"
            onClick={() => {
              editorRef.current?.insertToken({
                value: "/review",
                label: "/review",
                variant: "purple",
              });
              editorRef.current?.focus();
            }}
          />
        </HStack>
        <ChatComposer
          value={draft()}
          onChange={(value) => draft.set(value)}
          onSubmit={(value) => lastSent.set(value)}
          input={
            <ChatComposerInput
              handleRef={editorRef}
              value={draft()}
              onChange={(value) => draft.set(value)}
              label="Message input"
              placeholder="Type @ for people or / for commands…"
              maxRows={4}
              hasHistory={true}
              debounceMs={0}
              triggers={TRIGGERS}
            />
          }
        />
        <Text type="supporting" color="secondary">
          {draft() === ""
            ? "Type @ or / to open a trigger menu, or press Enter then Up to recall history."
            : `Serialized draft: ${draft()}`}
        </Text>
        {lastSent() !== "" && (
          <Text type="supporting" color="secondary">
            {`Sent: ${lastSent()}`}
          </Text>
        )}
      </VStack>
    </View>
  );
}

mount(App);
