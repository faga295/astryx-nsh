import { mount, Text } from "nsh";
import { OverflowList } from "astryx-nsh";

mount(() => <OverflowList maxVisibleItems={2} overflowRenderer={items => <Text>+{items.length}</Text>}>
  <Text>Design</Text><Text>Development</Text><Text>Sales</Text>
</OverflowList>);
