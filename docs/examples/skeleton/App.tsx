import { mount, View } from "nsh";
import { Skeleton } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Skeleton width={36} height={36} radius="rounded" />
  <Skeleton width="70%" height={16} index={1} />
</View>);
