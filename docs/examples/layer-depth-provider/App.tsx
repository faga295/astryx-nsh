import { mount, signal, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  HStack,
  LayerDepthProvider,
  LayerProvider,
  Text,
  useLayerDismissal,
  VStack,
} from "astryx-nsh";

function InnerCustomLayer(props: {
  onClose: () => void;
  registerCloseCheck: (fn: (() => boolean) | null) => void;
}) {
  const dismissal = useLayerDismissal({
    isActive: true,
    onDismiss: props.onClose,
  });

  props.registerCloseCheck(() => {
    if (dismissal.shouldDismissOnCloseRequest()) {
      props.onClose();
      return true;
    }
    return false;
  });

  return (
    <Card padding={3}>
      <VStack gap={2}>
        <HStack gap={2} align="center">
          <Badge label="Depth 1" variant="info" />
          <Text type="body" weight="bold">
            Inner custom layer
          </Text>
        </HStack>
        <Text type="supporting" color="secondary">
          Mounted inside LayerDepthProvider so close requests dismiss this layer before the outer layer.
        </Text>
        <Button label="Close inner layer" size="sm" onClick={props.onClose} />
      </VStack>
    </Card>
  );
}

function OuterCustomLayer(props: {
  onClose: () => void;
  onDismissLog: (label: string) => void;
  registerOuterCheck: (fn: (() => boolean) | null) => void;
  registerInnerCheck: (fn: (() => boolean) | null) => void;
}) {
  const innerOpen = signal(false);

  const dismissal = useLayerDismissal({
    isActive: true,
    onDismiss: props.onClose,
  });

  props.registerOuterCheck(() => {
    if (dismissal.shouldDismissOnCloseRequest()) {
      props.onClose();
      return true;
    }
    return false;
  });

  const closeInner = () => {
    props.registerInnerCheck(null);
    innerOpen.set(false);
    props.onDismissLog("Inner custom layer (Depth 1)");
  };

  return (
    <Card padding={3}>
      <VStack gap={3}>
        <HStack gap={2} align="center">
          <Badge label="Depth 0" variant="neutral" />
          <Text type="body" weight="bold">
            Outer custom layer
          </Text>
        </HStack>
        <HStack gap={2} wrap="wrap">
          <Button
            label={innerOpen() ? "Close inner layer" : "Open inner layer"}
            onClick={() => {
              if (innerOpen()) {
                closeInner();
              } else {
                innerOpen.set(true);
              }
            }}
          />
          <Button
            label="Close outer layer"
            variant="ghost"
            onClick={props.onClose}
          />
        </HStack>
        {innerOpen() ? (
          <LayerDepthProvider>
            <InnerCustomLayer
              onClose={closeInner}
              registerCloseCheck={props.registerInnerCheck}
            />
          </LayerDepthProvider>
        ) : null}
      </VStack>
    </Card>
  );
}

function App() {
  const outerOpen = signal(true);
  const lastDismissed = signal("None");
  let checkOuter: (() => boolean) | null = null;
  let checkInner: (() => boolean) | null = null;

  const closeOuter = () => {
    checkOuter = null;
    checkInner = null;
    outerOpen.set(false);
    lastDismissed.set("Outer custom layer (Depth 0)");
  };

  const dispatchCloseRequest = () => {
    if (checkInner?.()) return;
    checkOuter?.();
  };

  return (
    <View class="p-6">
      <LayerProvider>
        <VStack gap={3} width={420} maxWidth="100%">
          <HStack gap={2} wrap="wrap">
            <Button
              label={outerOpen() ? "Hide outer layer" : "Open outer layer"}
              onClick={() => {
                if (outerOpen()) {
                  closeOuter();
                } else {
                  outerOpen.set(true);
                }
              }}
            />
            <Button
              label="Dismiss topmost layer"
              variant="secondary"
              isDisabled={!outerOpen()}
              onClick={dispatchCloseRequest}
            />
          </HStack>
          <Text type="supporting" color="secondary">
            {`Last dismissed: ${lastDismissed()}`}
          </Text>
          {outerOpen() ? (
            <OuterCustomLayer
              onClose={closeOuter}
              onDismissLog={(label) => lastDismissed.set(label)}
              registerOuterCheck={(fn) => {
                checkOuter = fn;
              }}
              registerInnerCheck={(fn) => {
                checkInner = fn;
              }}
            />
          ) : null}
        </VStack>
      </LayerProvider>
    </View>
  );
}

mount(App);
