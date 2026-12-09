import { mount, View } from "nsh";
import {
  Heading,
  Layout,
  LayoutContent,
  LayoutFooter,
  LayoutHeader,
  Text,
} from "astryx-nsh";

mount(() => (
  <View class="h-80 p-6">
    <Layout
      header={
        <LayoutHeader>
          <Heading level={3}>Page Title</Heading>
        </LayoutHeader>
      }
      content={
        <LayoutContent>
          <Text type="body" color="secondary">
            Main content area. This is the scrollable center section of the layout.
          </Text>
        </LayoutContent>
      }
      footer={
        <LayoutFooter>
          <Text type="supporting" color="secondary">
            Footer: status bar or actions
          </Text>
        </LayoutFooter>
      }
    />
  </View>
));
