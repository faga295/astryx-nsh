import { mount, View } from "nsh";
import { BreadcrumbItem, Breadcrumbs } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Breadcrumbs>
      <BreadcrumbItem href="/">Home</BreadcrumbItem>
      <BreadcrumbItem href="/projects">Projects</BreadcrumbItem>
      <BreadcrumbItem isCurrent>My Project</BreadcrumbItem>
    </Breadcrumbs>
  </View>
));
