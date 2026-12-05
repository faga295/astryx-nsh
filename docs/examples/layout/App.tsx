import { mount, View } from "nsh";
import { Layout, LayoutHeader, LayoutFooter, LayoutContent, LayoutPanel } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Layout height="auto" defaultHasDividers header={<LayoutHeader>Workspace</LayoutHeader>} start={<LayoutPanel width={92}>Folders</LayoutPanel>} footer={<LayoutFooter>Ready</LayoutFooter>}>
    <LayoutContent isScrollable={false}>Document</LayoutContent>
  </Layout>
</View>);
