import { mount, signal, Text, View } from "nsh";
import { Icon, IconButton, Spinner } from "astryx-nsh";
import { Link, LinkProvider, useLinkify, useLinkComponent } from "astryx-nsh/Link";
import type { LinkRenderProps } from "astryx-nsh";

function App() {
  const clicks = signal(0);
  const actions = signal(0);
  const cancelled = signal(false);
  const Router = useLinkComponent();
  const href = {protocol: "https:", hostname: "example.org", pathname: "/messages"};
  const to = {pathname: "/inbox", state: {unread: true}};
  const ObjectRouter = useLinkComponent(p =>
    <Text>{p.href === href && p.to === to ? "Original destinations" : "Changed destinations"}</Text>);
  const route = (p: LinkRenderProps) => (
    <Link as="a" href={p.href} label={p.label} onClick={p.onClick}>
      {p.children}
    </Link>
  );
  return <View>
    <LinkProvider component={route}>
      <IconButton label="Share" href="/share" icon={<Icon icon="copy" />}
        onClick={() => clicks.update(n => n + 1)}
        clickAction={() => { actions.update(n => n + 1); }} />
      <Router href="/inbox">Inbox</Router>
    </LinkProvider>
    <Text>{useLinkify("See #12 and dev@example.org", {
      patterns: [{pattern: /#(\d+)/g, href: m => "/issues/" + m[1], label: m => "Issue " + m[1]}],
    })}</Text>
    <IconButton label="Cancel" href="https://example.org/cancel" icon={<Icon icon="close" />}
      onClick={event => event.preventDefault()} clickAction={() => { actions.update(n => n + 1); }}
      as={p => <Link as="a" href={p.href} label={p.label} onClick={e => {
        p.onClick?.(e);
        cancelled.set(e.defaultPrevented);
      }}>{p.children}</Link>} />
    <Text>{cancelled() ? "Router observed cancellation" : "Ready to cancel"}</Text>
    <ObjectRouter href={href} to={to}>Messages</ObjectRouter>
    <Spinner label="Sync" />
    <Text>{`Clicks ${clicks()} Actions ${actions()}`}</Text>
  </View>;
}
mount(App);
