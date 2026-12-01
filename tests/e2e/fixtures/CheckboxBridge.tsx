import { mount, signal, Text, View } from "nsh";
import { Button, CheckboxInput } from "astryx-nsh";

// Each asynchronous operation is completed by a button, making pending states
// deterministic on both the headless driver and real native windows.
function App() {
  const protocol = signal("Protocol ready");
  let changedEvent: unknown;
  const cancelled = signal("Cancellation ready");
  let cancelledActions = 0;
  const ignoredPromise = signal("Void callback ready");
  let finishOnChange: (() => void) | undefined;
  const deferred = signal("Deferred ready");
  let deferredAttempts = 0;
  let completeDeferred: (() => void) | undefined;
  let rejectDeferred: (() => void) | undefined;
  const thrown = signal(0);
  const adopted = signal(false);
  const concurrent = signal("Concurrent ready");
  let concurrentAttempts = 0;
  let completed = 0;
  const finishes: Array<() => void> = [];
  const focus = signal("Focus ready");
  const lateCancellation = signal("Late cancellation ready");
  const lateAction = signal("Late action ready");

  return (
    <View class="flex-1 gap-2 p-4">
      <CheckboxInput label="Protocol" htmlName="choice" value="indeterminate"
        onChange={(checked, event) => {
          changedEvent = event;
          protocol.set(`Change ${checked}/${event.target.checked}/${event.target.indeterminate}/${event.target.name}/${event.target.value}/${event.currentTarget === event.target}`);
        }}
        changeAction={(checked, event) => {
          protocol.set(`${protocol()}; Action ${checked}/${event === changedEvent}/${event.defaultPrevented}`);
        }} />
      <Text>{protocol()}</Text>

      <CheckboxInput label="Cancel action" value={false}
        onChange={(_, event) => {
          event.preventDefault();
          cancelled.set(`Cancelled ${event.defaultPrevented}; actions ${cancelledActions}`);
        }}
        changeAction={() => { cancelledActions++; cancelled.set("Unexpected cancelled action"); }} />
      <Text>{cancelled()}</Text>

      <CheckboxInput label="Void callback" value={false}
        onChange={() => {
          ignoredPromise.set("Void onChange started");
          return new Promise<void>((resolve) => { finishOnChange = resolve; });
        }}
        changeAction={() => ignoredPromise.set("Action before onChange promise settles")} />
      <Button label="Finish void callback" onClick={() => {
        finishOnChange?.();
        ignoredPromise.set("Void onChange promise settled");
      }} />
      <Text>{ignoredPromise()}</Text>

      <CheckboxInput label="Deferred action" value={false}
        changeAction={() => {
          deferredAttempts++;
          deferred.set(`Deferred started ${deferredAttempts}`);
          return new Promise<void>((resolve, reject) => {
            completeDeferred = () => { deferred.set(`Deferred resolved ${deferredAttempts}`); resolve(); };
            rejectDeferred = () => { deferred.set(`Deferred rejected ${deferredAttempts}`); reject(new Error("Expected checkbox test rejection")); };
          });
        }} />
      <Button label="Resolve deferred" onClick={() => completeDeferred?.()} />
      <Button label="Reject deferred" onClick={() => rejectDeferred?.()} />
      <Text>{deferred()}</Text>

      <CheckboxInput label="Throwing action" value={false}
        changeAction={() => {
          thrown.set(thrown() + 1);
          throw new Error("Expected checkbox test throw");
        }} />
      <Text>{`Thrown attempts ${thrown()}`}</Text>

      <CheckboxInput label="Adopted value" value={adopted()}
        onChange={(checked) => adopted.set(checked)}
        changeAction={(checked) => {
          concurrentAttempts++;
          concurrent.set(`Concurrent started ${concurrentAttempts}; requested ${checked}; finished ${completed}`);
          return new Promise<void>((resolve) => {
            finishes.push(() => {
              completed++;
              concurrent.set(`Concurrent started ${concurrentAttempts}; finished ${completed}`);
              resolve();
            });
          });
        }} />
      <Button label="Finish newest action" onClick={() => finishes.pop()?.()} />
      <Text>{concurrent()}</Text>

      <CheckboxInput label="Focus payload" htmlName="focus-field" value="indeterminate"
        onFocus={(event) => focus.set(`Focused ${event.target.name}/${event.target.indeterminate}/${event.target === event.currentTarget}`)}
        onBlur={(event) => focus.set(`Blurred ${event.target.name}/${event.target.indeterminate}/${event.target === event.currentTarget}`)} />
      <Button label="Leave focus payload" />
      <Text>{focus()}</Text>

      <CheckboxInput label="Late cancellation" value={false}
        onChange={async (_, event) => {
          await Promise.resolve();
          event.preventDefault();
          lateCancellation.set(`Late defaultPrevented ${event.defaultPrevented}`);
        }}
        changeAction={() => lateAction.set("Late cancellation action ran")} />
      <Text>{lateCancellation()}</Text>
      <Text>{lateAction()}</Text>
    </View>
  );
}

mount(App);
