import { mount, View } from "nsh";
import { Banner, Stack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack direction="vertical" gap={3} maxWidth={800}>
      <Banner status="info" title="A new software update is available." />
      <Banner status="success" title="Your changes have been saved." />
      <Banner
        status="warning"
        title="Your trial expires in 3 days."
        description="Upgrade to keep access to all features."
      />
      <Banner
        status="error"
        title="Payment failed."
        description="Update your billing information to continue."
      />
    </Stack>
  </View>
));
