import { mount } from "nsh";
import { SideNav, SideNavHeading, SideNavItem, SideNavSection } from "astryx-nsh";
mount(() => <SideNav collapsible header={<SideNavHeading heading="Workspace" />}>
  <SideNavSection title="Browse">
    <SideNavItem label="Home" icon="home" isSelected />
    <SideNavItem label="Settings" icon="settings" />
  </SideNavSection>
</SideNav>);
