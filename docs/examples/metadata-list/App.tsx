import { mount, View } from "nsh";
import { MetadataList, MetadataListItem } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <MetadataList>
      <MetadataListItem label="Name">MetadataList</MetadataListItem>
      <MetadataListItem label="Status">Active</MetadataListItem>
      <MetadataListItem label="Owner">Joey</MetadataListItem>
    </MetadataList>
  </View>
));
