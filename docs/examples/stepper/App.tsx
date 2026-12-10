import { mount, signal, View } from "nsh";
import { Step, Stepper } from "astryx-nsh";

function App() {
  const active = signal(2);
  return (
    <View class="p-6">
      <View class="w-full" style={{ maxWidth: 640 }}>
        <Stepper
          activeStep={active()}
          orientation="horizontal"
          onStepClick={(step) => active.set(step)}
        >
          <Step step={0} label="Cart" />
          <Step step={1} label="Shipping" />
          <Step step={2} label="Payment" />
          <Step step={3} label="Review" />
          <Step step={4} label="Confirm" />
        </Stepper>
      </View>
    </View>
  );
}

mount(App);
