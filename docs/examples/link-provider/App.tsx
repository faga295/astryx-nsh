import { mount, signal, View } from "nsh";
import {
  Badge,
  HStack,
  Link,
  LinkProvider,
  Text,
  VStack,
  type LinkRenderProps,
} from "astryx-nsh";

function App() {
  const currentRoute = signal("/overview");

  function RouterLink(props: LinkRenderProps) {
    const destination = String(props.to ?? props.href ?? "/");
    return (
      <Link
        as="a"
        href={destination}
        hasUnderline={props.hasUnderline}
        isStandalone={props.isStandalone}
        onClick={(event) => {
          event.preventDefault();
          props.onClick?.(event);
          currentRoute.set(destination);
        }}
      >
        {props.children}
      </Link>
    );
  }

  return (
    <View class="p-6">
      <LinkProvider component={RouterLink}>
        <VStack gap={3}>
          <HStack gap={2} align="center">
            <Text type="supporting" color="secondary">
              Active route:
            </Text>
            <Badge label={currentRoute()} variant="info" />
          </HStack>
          <HStack gap={4} align="center">
            <Link href="/overview" isStandalone>
              Overview
            </Link>
            <Link href="/settings" isStandalone>
              Settings
            </Link>
            <Link href="/billing" isStandalone>
              Billing
            </Link>
            <Link
              as="a"
              href="https://example.com"
              isStandalone
              isExternalLink
              onClick={(event) => event.preventDefault()}
            >
              External (as="a")
            </Link>
          </HStack>
        </VStack>
      </LinkProvider>
    </View>
  );
}

mount(App);
