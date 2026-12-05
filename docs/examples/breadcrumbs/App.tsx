import { mount, View } from "nsh";
import { Breadcrumbs, BreadcrumbItem } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Breadcrumbs>
    <BreadcrumbItem href="/">Home</BreadcrumbItem>
    <BreadcrumbItem menu={[{label: "Open projects"}]}>Projects</BreadcrumbItem>
    <BreadcrumbItem isCurrent>Editor</BreadcrumbItem>
  </Breadcrumbs>
</View>);
