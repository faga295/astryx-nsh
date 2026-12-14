import { Input } from "nsh/base";
import { mount, signal, View, type InputRef } from "nsh";
import { FieldLabel, Stack } from "astryx-nsh";

function App() {
  const slug = signal("astryx-docs");
  let slugInput: InputRef | undefined;

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width={340}>
        <View>
          <FieldLabel
            label="Workspace slug"
            inputID="workspace-slug"
            labelID="workspace-slug-label"
            description="Lowercase letters, numbers, and hyphens."
            descriptionID="workspace-slug-desc"
            labelIcon="search"
            labelTooltip="Appears in your workspace URL path."
            isRequired
            onLabelPress={() => slugInput?.focus()}
          />
          <Input
            ref={(node) => {
              slugInput = node;
            }}
            nativeID="workspace-slug"
            accessibilityLabel="Workspace slug"
            accessibilityDescription="Lowercase letters, numbers, and hyphens."
            class="h-8 rounded-lg border px-3"
            value={slug()}
            onChange={(event) => slug.set(event.value)}
          />
        </View>
        <FieldLabel
          label="Custom domain"
          inputID="custom-domain"
          description="Can be configured later in workspace settings."
          isOptional
        />
        <FieldLabel
          label="Archived permissions"
          inputID="archived-permissions"
          description="Group label in disabled presentation."
          isGroupLabel
          isDisabled
        />
      </Stack>
    </View>
  );
}

mount(App);
