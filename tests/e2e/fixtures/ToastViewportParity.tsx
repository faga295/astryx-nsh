import { mount, signal, Text, View, type JSX, type ViewRef } from "nsh";
import { Button } from "astryx-nsh/native";
import { InternationalizationProvider } from "astryx-nsh/i18n";
import { Toast, ToastViewport, useToast } from "astryx-nsh/Toast";

function AlignmentProbe() {
  const showToast = useToast();
  return (
    <View style={{ padding: 16, gap: 8 }}>
      <Button
        label="Show Short"
        onClick={() => {
          showToast({
            body: "Short",
            endContent: "END_SHORT",
            isAutoHide: false,
          });
        }}
      />
      <Button
        label="Show Wide"
        onClick={() => {
          showToast({
            body: "A much longer toast notification message for trailing edge",
            endContent: "END_WIDE",
            isAutoHide: false,
          });
        }}
      />
    </View>
  );
}

function SiblingWrapper(props: { children?: JSX.Element }) {
  return <ToastViewport children={props.children} />;
}

function SiblingTrigger() {
  const showToast = useToast();
  return (
    <Button
      label="Trigger Sibling Toast"
      onClick={() => {
        showToast({
          body: "Sibling Toast Body",
          endContent: "SIBLING_END",
          isAutoHide: false,
        });
      }}
    />
  );
}

function StabilityProbe() {
  const showToast = useToast();
  let mountCountA = 0;
  const hideLog = signal("hides=");

  return (
    <View style={{ padding: 16, gap: 8 }}>
      <Button
        label="Show Stateful A"
        onClick={() => {
          showToast({
            uniqueID: "toast-a",
            body: "Body A1",
            autoHideDuration: 400,
            onHide: (r) => hideLog.update((s) => `${s}A1:${r};`),
            renderContent: (toast) => {
              mountCountA += 1;
              const clicks = signal(0);
              return (
                <View style={{ flexDirection: "row", gap: 6 }}>
                  <Text>{toast.body}</Text>
                  <Button
                    label="Inc A"
                    onClick={() => clicks.update((n) => n + 1)}
                  />
                  <Text>{`clicks=${clicks()} m=${mountCountA}`}</Text>
                </View>
              );
            },
          });
        }}
      />
      <Button
        label="Ignore A"
        onClick={() => {
          showToast({
            uniqueID: "toast-a",
            body: "Ignored A",
            collisionBehavior: "ignore",
          });
        }}
      />
      <Button
        label="Show B"
        onClick={() => {
          showToast({
            uniqueID: "toast-b",
            body: "Toast B",
            autoHideDuration: 5000,
          });
        }}
      />
      <Button
        label="Overwrite B"
        onClick={() => {
          showToast({
            uniqueID: "toast-b",
            body: "Toast B2",
            autoHideDuration: 5000,
          });
        }}
      />
      <Button
        label="Show Rich JSX"
        onClick={() => {
          showToast({
            body: (
              <View>
                <Text>Rich JSX Body</Text>
              </View>
            ),
            endContent: (
              <Button
                label="Undo Action"
                onClick={() => hideLog.update((s) => `${s}undo;`)}
              />
            ),
            isAutoHide: false,
          });
        }}
      />
      <Text>{hideLog()}</Text>
    </View>
  );
}

function App() {
  const mode = signal<string>("align-ltr");
  const rtlLocale = signal("ar");
  const ready = signal(false);
  const maxVis = signal(0);
  const hostId = signal("toast-host-1");
  const hostLabel = signal("Toast region 1");
  const gotRef = signal("ref=no");
  let spreadGetterReads = 0;

  const spreadProps = {
    get accessibilityDescription() {
      spreadGetterReads += 1;
      return `desc-${hostId()}`;
    },
  };

  return (
    <View style={{ flex: 1 }}>
      {mode() === "align-ltr" && (
        <View style={{ flex: 1 }}>
          <View style={{ flexDirection: "row", gap: 4 }}>
            <Button label="Go RTL" onClick={() => mode.set("align-rtl")} />
            <Button
              label="Go Sibling Omitted"
              onClick={() => mode.set("sibling-omitted")}
            />
            <Button
              label="Go Sibling Undef"
              onClick={() => mode.set("sibling-undef")}
            />
            <Button
              label="Go Sibling Null"
              onClick={() => mode.set("sibling-null")}
            />
            <Button
              label="Go Dynamic Child"
              onClick={() => mode.set("dynamic-child")}
            />
            <Button
              label="Go Host Props"
              onClick={() => mode.set("host-props")}
            />
            <Button
              label="Go Stability"
              onClick={() => mode.set("stability")}
            />
            <Button label="Go MaxZero" onClick={() => mode.set("max-zero")} />
          </View>
          <ToastViewport position="bottomEnd">
            <AlignmentProbe />
          </ToastViewport>
        </View>
      )}

      {mode() === "align-rtl" && (
        <InternationalizationProvider locale={rtlLocale()}>
          <Button
            label="Toggle Locale"
            onClick={() => rtlLocale.set(rtlLocale() === "ar" ? "en" : "ar")}
          />
          <ToastViewport position="bottomEnd">
            <AlignmentProbe />
          </ToastViewport>
        </InternationalizationProvider>
      )}

      {mode() === "sibling-omitted" && (
        <View style={{ flex: 1, gap: 20 }}>
          <View testID="main-omitted" style={{ flex: 1 }}>
            <Text>Main Omitted</Text>
            <SiblingTrigger />
          </View>
          <ToastViewport />
        </View>
      )}

      {mode() === "sibling-undef" && (
        <View style={{ flex: 1, gap: 20 }}>
          <View testID="main-undef" style={{ flex: 1 }}>
            <Text>Main Undef</Text>
          </View>
          <SiblingWrapper />
        </View>
      )}

      {mode() === "sibling-null" && (
        <View style={{ flex: 1, gap: 20 }}>
          <View testID="main-null" style={{ flex: 1 }}>
            <Text>Main Null</Text>
          </View>
          <ToastViewport>{null}</ToastViewport>
        </View>
      )}

      {mode() === "dynamic-child" && (
        <View style={{ flex: 1, gap: 20 }}>
          <View testID="dynamic-main" style={{ flex: 1 }}>
            <Button label="Make Ready" onClick={() => ready.set(true)} />
          </View>
          <ToastViewport>
            {ready() && <Text>Dynamic Child Loaded</Text>}
          </ToastViewport>
        </View>
      )}

      {mode() === "host-props" && (
        <View style={{ flex: 1, padding: 16, gap: 8 }}>
          <Button
            label="Update Host Props"
            onClick={() => {
              hostId.set("toast-host-2");
              hostLabel.set("Toast region 2");
            }}
          />
          <Toast
            {...spreadProps}
            testID={hostId()}
            accessibilityLabel={hostLabel()}
            ref={(r: ViewRef | null) => {
              if (r) gotRef.set("ref=yes");
            }}
            body="Standalone Host Toast"
            isAutoHide={false}
          />
          <Text>{() => `${gotRef()} reads=${spreadGetterReads}`}</Text>
        </View>
      )}

      {mode() === "stability" && (
        <ToastViewport>
          <StabilityProbe />
        </ToastViewport>
      )}

      {mode() === "max-zero" && (
        <View style={{ flex: 1 }}>
          <Button label="Set Negative" onClick={() => maxVis.set(-1)} />
          <ToastViewport maxVisible={maxVis()}>
            <AlignmentProbe />
          </ToastViewport>
        </View>
      )}
    </View>
  );
}

mount(App);
