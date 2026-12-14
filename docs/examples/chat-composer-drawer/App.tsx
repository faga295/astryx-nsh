import { mount, signal, View } from "nsh";
import {
  Button,
  ChatComposer,
  ChatComposerDrawer,
  HStack,
  Icon,
  Text,
  Token,
  VStack,
} from "astryx-nsh";

const INITIAL_FILES = [
  "design-spec.pdf",
  "api-schema.json",
  "screenshot.png",
];

function App() {
  const files = signal<string[]>(INITIAL_FILES);
  const collapsed = signal(false);
  const lastSent = signal("");

  const removeFile = (name: string) => {
    files.update((items) => items.filter((item) => item !== name));
  };

  return (
    <View class="p-6">
      <VStack gap={3} width={480} maxWidth="100%">
        <ChatComposer
          placeholder="Ask about these attachments…"
          onSubmit={(value) => lastSent.set(value)}
          drawer={
            <ChatComposerDrawer
              count={files().length > 0 ? files().length : undefined}
              label="Attachments"
              isCollapsed={collapsed()}
              onCollapsedChange={(next) => collapsed.set(next)}
            >
              <HStack gap={1} wrap="wrap">
                {files().length === 0 ? (
                  <Button
                    label="Restore attachments"
                    variant="ghost"
                    size="sm"
                    onClick={() => {
                      files.set(INITIAL_FILES);
                      collapsed.set(false);
                    }}
                  />
                ) : (
                  files().map((name) => (
                    <Token
                      label={name}
                      icon={<Icon icon="document" size="sm" color="inherit" />}
                      onRemove={() => removeFile(name)}
                    />
                  ))
                )}
              </HStack>
            </ChatComposerDrawer>
          }
          footerActions={
            <Button
              label={collapsed() ? "Expand drawer" : "Collapse drawer"}
              variant="ghost"
              size="sm"
              isDisabled={files().length === 0}
              onClick={() => collapsed.update((value) => !value)}
            />
          }
        />
        <Text type="supporting" color="secondary">
          {files().length === 0
            ? "No attachments remaining"
            : `${files().length} attachments · ${collapsed() ? "Collapsed" : "Expanded"}`}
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
