import { mount, View } from "nsh";
import {
  Badge,
  Button,
  Icon,
  MediaTheme,
  Section,
  Stack,
  Text,
  ToastViewport,
  useToast,
} from "astryx-nsh";

function MediaThemeDemo() {
  const showToast = useToast();
  return (
    <View class="p-6">
      <View
        class="max-w-full justify-end rounded-xl"
        style={{ width: 360, minHeight: 230, backgroundColor: "#0a1317" }}
      >
        <Section variant="transparent" padding={4}>
          <MediaTheme mode="dark">
            <Stack direction="vertical" gap={3}>
              <Stack direction="horizontal" gap={2} vAlign="center">
                <Icon icon="info" size="md" />
                <Text type="body" weight="bold">
                  Media overlay
                </Text>
                <Badge label="Live" />
              </Stack>
              <Text type="supporting" color="secondary">
                Text, icons, badges, and button variants inherit legible colors
                on top of the dark image treatment.
              </Text>
              <Stack direction="horizontal" gap={2} wrap="wrap">
                <Button
                  label="Primary"
                  variant="primary"
                  size="sm"
                  onClick={() =>
                    showToast({
                      body: "Demo: the primary action would run here",
                    })
                  }
                />
                <Button
                  label="Secondary"
                  variant="secondary"
                  size="sm"
                  onClick={() =>
                    showToast({
                      body: "Demo: the secondary action would run here",
                    })
                  }
                />
                <Button
                  label="Ghost"
                  variant="ghost"
                  size="sm"
                  onClick={() =>
                    showToast({
                      body: "Demo: the ghost action would run here",
                    })
                  }
                />
              </Stack>
            </Stack>
          </MediaTheme>
        </Section>
      </View>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <MediaThemeDemo />
    </ToastViewport>
  );
}

mount(App);
