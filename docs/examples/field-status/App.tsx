import { mount, View } from "nsh";
import { FieldStatus, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <VStack gap={4}>
      <FieldStatus
        type="error"
        message="This field is required"
        variant="detached"
      />
      <FieldStatus
        type="warning"
        message="This username is already taken by another team"
        variant="detached"
      />
      <FieldStatus
        type="success"
        message="Your changes have been saved"
        variant="detached"
      />
    </VStack>
  </View>
));
