import { mount, signal, Text, View } from "nsh";
import { Button, FieldStatus, type InputStatusType } from "astryx-nsh";

const messages: Record<InputStatusType, string> = {
  error: "Workspace slug is already taken.",
  warning: "Caps Lock is enabled.",
  success: "Workspace slug is available.",
};

function App() {
  const statusType = signal<InputStatusType>("error");

  return (
    <View class="w-80 gap-4 p-6">
      <View class="flex-row gap-2">
        <Button
          label="Error"
          size="sm"
          variant={statusType() === "error" ? "primary" : "secondary"}
          onClick={() => statusType.set("error")}
        />
        <Button
          label="Warning"
          size="sm"
          variant={statusType() === "warning" ? "primary" : "secondary"}
          onClick={() => statusType.set("warning")}
        />
        <Button
          label="Success"
          size="sm"
          variant={statusType() === "success" ? "primary" : "secondary"}
          onClick={() => statusType.set("success")}
        />
      </View>

      <View class="gap-1">
        <Text>Detached variant</Text>
        <FieldStatus
          id="detached-status"
          type={statusType()}
          message={messages[statusType()]}
          variant="detached"
        />
      </View>

      <View>
        <View class="rounded-lg border border-neutral-300 bg-white px-3 py-2">
          <Text>workspace-alpha</Text>
        </View>
        <FieldStatus
          id="attached-status"
          type={statusType()}
          message={messages[statusType()]}
          variant="attached"
        />
      </View>
    </View>
  );
}

mount(App);
