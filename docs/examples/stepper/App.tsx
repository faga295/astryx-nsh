import { mount, signal, View } from "nsh";
import { Step, Stepper } from "astryx-nsh";

function App() {
  const activeStep = signal(1);
  return (
    <View class="p-6" style={{ width: 440 }}>
      <Stepper
        activeStep={activeStep()}
        onStepClick={(step) => activeStep.set(step)}
      >
        <Step step={0} label="Cart" />
        <Step step={1} label="Shipping" />
        <Step step={2} label="Payment" />
      </Stepper>
    </View>
  );
}

mount(App);
