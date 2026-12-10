import { mount, View } from "nsh";
import {
  Button,
  Icon,
  NavIcon,
  Stack,
  ToastViewport,
  TopNav,
  TopNavHeading,
  TopNavItem,
  useToast,
} from "astryx-nsh";

function TopNavDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <Stack width={600} maxWidth="100%">
        <TopNav
          label="Main navigation"
          heading={
            <TopNavHeading
              heading="My App"
              logo={<NavIcon icon={<Icon icon="box" size="sm" />} />}
            />
          }
          startContent={
            <>
              <TopNavItem label="Home" href="#" isSelected />
              <TopNavItem label="Products" href="#" />
              <TopNavItem label="About" href="#" />
            </>
          }
          endContent={
            <>
              <Button
                label="Search"
                variant="ghost"
                icon={<Icon icon="search" color="inherit" />}
                isIconOnly
                onClick={() =>
                  showToast({ body: "Demo: search would open here" })
                }
              />
              <Button
                label="Notifications"
                variant="ghost"
                icon={<Icon icon="notification" color="inherit" />}
                isIconOnly
                onClick={() =>
                  showToast({
                    body: "Demo: your notifications would open here",
                  })
                }
              />
              <Button
                label="Profile"
                variant="ghost"
                icon={<Icon icon="users" color="inherit" />}
                isIconOnly
                onClick={() =>
                  showToast({
                    body: "Demo: your profile menu would open here",
                  })
                }
              />
            </>
          }
        />
      </Stack>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <TopNavDemo />
    </ToastViewport>
  );
}

mount(App);
