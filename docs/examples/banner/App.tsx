import { mount, View } from "nsh";
import { Banner } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Banner
      status="info"
      title="System maintenance scheduled"
      description="The platform will be briefly unavailable on Sunday from 2–4 AM PST."
    />
  </View>
));
