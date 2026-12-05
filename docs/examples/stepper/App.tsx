import { mount, signal, View } from "nsh";
import { Step, Stepper } from "astryx-nsh";

function App() {
  const activeStep = signal(1);
  return <View class="w-96 p-6">
    <Stepper activeStep={activeStep()} onStepClick={idx => activeStep.set(idx)}>
      <Step step={0} label="Account" />
      <Step step={1} label="Profile" description="Basic details" />
      <Step step={2} label="Review" isOptional />
    </Stepper>
  </View>;
}

mount(App);
