import { Input } from "nsh/base";
import { mount, signal, View, type InputRef } from "nsh";
import { Field, Stack } from "astryx-nsh";

function App() {
  const email = signal("");
  let control: InputRef | undefined;
  const isInvalid = () => email().length > 0 && !email().includes("@");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={3} width={320}>
        <Field
          label="Email"
          inputID="field-email"
          description="We will never share your email."
          descriptionID="field-email-desc"
          isRequired
          status={
            isInvalid()
              ? {
                  type: "error",
                  message: "Enter a valid email address.",
                  messageID: "field-email-status",
                }
              : undefined
          }
          statusVariant="detached"
          onLabelPress={() => control?.focus()}
        >
          <Input
            ref={(node) => {
              control = node;
            }}
            nativeID="field-email"
            accessibilityLabel="Email"
            accessibilityDescription={
              isInvalid()
                ? "We will never share your email. Enter a valid email address."
                : "We will never share your email."
            }
            placeholder="you@example.com"
            class="h-8 rounded-lg border px-3"
            value={email()}
            onChange={(event) => email.set(event.value)}
          />
        </Field>
      </Stack>
    </View>
  );
}

mount(App);
