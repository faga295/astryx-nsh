import { mount, signal, Text, View } from "nsh";
import { InputGroup, InputGroupText, useInputGroup } from "astryx-nsh/InputGroup";
import { Button } from "astryx-nsh/native";

function ContextProbe() {
  const ctx = useInputGroup();
  return (
    <Text>
      {`CTX:${ctx ? `${ctx.isInGroup}|${ctx.labelID}|${ctx.describedByIDs ?? "none"}` : "null"}`}
    </Text>
  );
}

mount(() => {
  const labelId = signal<string | undefined>("custom-label-1");
  const descId = signal<string | undefined>("custom-desc-1");
  const statusId = signal<string | undefined>("custom-status-1");

  return (
    <View style={{ width: 480, padding: 16, gap: 12 }}>
      <InputGroup
        label="Budget"
        labelID={labelId()}
        description="Monthly cap"
        descriptionID={descId()}
        status={{ type: "error", message: "Too high" }}
        statusID={statusId()}
      >
        <InputGroupText>$</InputGroupText>
        <ContextProbe />
      </InputGroup>
      <Button
        label="UpdateGroupIDs"
        onClick={() => {
          labelId.set("custom-label-2");
          descId.set("custom-desc-2");
          statusId.set("custom-status-2");
        }}
      />
    </View>
  );
});
