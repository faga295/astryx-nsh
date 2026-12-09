import { mount, View } from "nsh";
import { HoverCard, Link, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <HoverCard
      content={<Text type="body">Additional details shown on hover.</Text>}
    >
      <Link href="#" onClick={(event) => event.preventDefault()}>
        Hover for details
      </Link>
    </HoverCard>
  </View>
));
