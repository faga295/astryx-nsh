import { mount, View } from "nsh";
import {
  Card,
  HStack,
  Icon,
  IconButton,
  Text,
  ToastViewport,
  VisuallyHidden,
  VStack,
  useImperativeAlertDialog,
  useToast,
} from "astryx-nsh";

const actions = [
  { label: "Download", icon: "download" },
  { label: "Share", icon: "share" },
  { label: "Delete", icon: "delete" },
] as const;

function VisuallyHiddenDemo() {
  const showToast = useToast();
  const confirm = useImperativeAlertDialog();

  return (
    <View class="p-6">
      <VStack gap={5} hAlign="center">
        <HStack gap={6} vAlign="stretch" wrap="wrap" hAlign="center">
          <Card variant="muted">
            <VStack gap={4} hAlign="center">
              <Text type="supporting" color="secondary">
                What you see
              </Text>
              <HStack gap={2}>
                {actions.map(({ label, icon }) => (
                  <IconButton
                    label={label}
                    icon={<Icon icon={icon} />}
                    variant="ghost"
                    onClick={() =>
                      label === "Delete"
                        ? confirm.show({
                            title: "Delete this item?",
                            description: "This demo won't delete anything.",
                            actionLabel: "Delete",
                            onAction: () => {
                              confirm.hide();
                              showToast({
                                body: "Demo: the item would be deleted here",
                              });
                            },
                          })
                        : showToast({
                            body: `Demo: the ${label.toLowerCase()} action would run here`,
                          })
                    }
                  />
                ))}
              </HStack>
            </VStack>
          </Card>

          <Card variant="muted">
            <VStack gap={4} hAlign="start">
              <HStack gap={2} vAlign="center">
                <Icon icon="microphone" size="sm" />
                <Text type="supporting" color="secondary">
                  What a screen reader hears
                </Text>
              </HStack>
              <VStack gap={2}>
                {actions.map(({ label }) => (
                  <Text type="body">{label}, button</Text>
                ))}
              </VStack>
            </VStack>
          </Card>
        </HStack>

        <VisuallyHidden as="div" accessibilityLiveRegion="polite">
          Actions available: Download, Share, Delete.
        </VisuallyHidden>
        {confirm.element}
      </VStack>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <VisuallyHiddenDemo />
    </ToastViewport>
  );
}

mount(App);
