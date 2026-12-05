import { mount, View } from "nsh";
import { MetadataList, MetadataListItem } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <MetadataList title="Build" maxNumOfItems={1}>
    <MetadataListItem label="Version">1.0</MetadataListItem>
    <MetadataListItem label="Channel">Stable</MetadataListItem>
  </MetadataList>
</View>);
