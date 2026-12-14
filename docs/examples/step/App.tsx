import { mount, signal, View } from "nsh";
import { Badge, Button, Stack, Step, Stepper, Text } from "astryx-nsh";

function App() {
  const active = signal(1);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={5}>
        <View class="w-full" style={{ maxWidth: 480 }}>
          <Stepper
            activeStep={active()}
            orientation="vertical"
            onStepClick={(step) => active.set(step)}
          >
            <Step
              step={0}
              label="Account details"
              description="Verified workspace profile"
              status="success"
            />
            <Step
              step={1}
              label="Billing address"
              description="Used for invoices and tax calculation"
              endContent={<Badge label="Required" variant="info" />}
            >
              <Text type="supporting" color="secondary">
                100 Main St, San Francisco, CA
              </Text>
            </Step>
            <Step
              step={2}
              label="Tax exemption"
              description="Upload resale certificate if applicable"
              isOptional
              indicator="number"
            />
            <Step
              step={3}
              label="Confirm order"
              description="Complete billing address before confirming"
              isDisabled
            />
          </Stepper>
        </View>

        <Stack direction="horizontal" gap={2}>
          <Button
            label="Previous"
            variant="secondary"
            size="sm"
            isDisabled={active() <= 0}
            onClick={() => active.set(Math.max(0, active() - 1))}
          />
          <Button
            label="Next"
            variant="primary"
            size="sm"
            isDisabled={active() >= 2}
            onClick={() => active.set(Math.min(2, active() + 1))}
          />
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
