import { mount, signal, Text, View } from "nsh";
import {
  Button,
  InputGroup,
  InputGroupText,
  TextInput,
  type InputGroupSize,
} from "astryx-nsh";

function App() {
  const domain = signal("acme");
  const saved = signal("acme.astryx.app");
  const size = signal<InputGroupSize>("md");

  const status = () =>
    domain().trim().length === 0
      ? { type: "error" as const, message: "Enter a subdomain before saving." }
      : undefined;

  return (
    <View class="w-full max-w-96 gap-4 p-6">
      <View class="flex-row gap-2">
        <Button
          label="Small"
          size="sm"
          variant={size() === "sm" ? "primary" : "secondary"}
          onClick={() => size.set("sm")}
        />
        <Button
          label="Medium"
          size="sm"
          variant={size() === "md" ? "primary" : "secondary"}
          onClick={() => size.set("md")}
        />
        <Button
          label="Large"
          size="sm"
          variant={size() === "lg" ? "primary" : "secondary"}
          onClick={() => size.set("lg")}
        />
      </View>

      <InputGroup
        label="Workspace domain"
        description="Size and disabled state propagate to nested inputs, addons, and buttons."
        size={size()}
        status={status()}
      >
        <InputGroupText>https://</InputGroupText>
        <TextInput
          label="Domain"
          isLabelHidden
          value={domain()}
          onChange={(next) => domain.set(next)}
        />
        <InputGroupText>.astryx.app</InputGroupText>
        <Button
          label="Save"
          variant="primary"
          onClick={() => {
            if (domain().trim().length > 0) {
              saved.set(`${domain().trim()}.astryx.app`);
            }
          }}
        />
      </InputGroup>

      <InputGroup label="Locked endpoint" isDisabled>
        <InputGroupText>https://</InputGroupText>
        <TextInput label="Read-only host" isLabelHidden value="api.astryx.app" />
        <Button label="Copy" />
      </InputGroup>

      <Text>{`Saved: https://${saved()}`}</Text>
    </View>
  );
}

mount(App);
