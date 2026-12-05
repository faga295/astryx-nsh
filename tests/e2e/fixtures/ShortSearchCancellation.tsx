import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead, Button, Tokenizer, Typeahead, type SearchSource} from "astryx-nsh";

function App() {
  const log = signal("");
  let release: (() => void) | undefined;
  let releaseNew: (() => void) | undefined;
  const mounted = signal(true);
  const alternate = signal(false);
  const idleMounted = signal(true);
  const events: string[] = [];
  function record(event: string) {
    events.push(event);
    log.set(events.join(" / "));
  }
  const source: SearchSource = {
    bootstrap() { record("bootstrap"); return [{id: "focus", label: "Focus result"}]; },
    search(query, context) {
      record("search " + query);
      if (query === "pending" || query === "pending-new") {
        context?.update([{id: "partial", label: query === "pending" ? "Partial match" : "New partial"}]);
        return new Promise(resolve => {
          if (query === "pending") {
            release = () => {
              context?.update([{id: "stale", label: "Stale batch"}]);
              resolve([{id: "old", label: "Old answer"}]);
            };
          } else {
            releaseNew = () => resolve([{id:"latest", label:"Latest answer"}]);
          }
        });
      }
      return [{id: query, label: "Match " + query}];
    },
    cancel() { record("cancel"); },
  };
  const replacement: SearchSource = {
    bootstrap: () => [],
    search(q) { record("replacement search " + q); return [{id: q, label: "Replacement " + q}]; },
    cancel() { record("replacement cancel"); },
  };
  const idle: SearchSource = {
    bootstrap: () => [], search: () => [], cancel() { record("idle cancel"); },
  };
  return <View>
    <View onMouseEnter={() => { release?.(); record("released"); }}><Text>Deliver old answer</Text></View>
    <View onMouseEnter={() => { releaseNew?.(); record("new settled"); }}><Text>Deliver new answer</Text></View>
    <BaseTypeahead aria-label="First search" value={null} onChange={() => {}} debounceMs={0}
      onOpenChange={open => record(open ? "first opened" : "first closed")} searchSource={source} />
    <BaseTypeahead aria-label="Derived" value={null} onChange={() => {}} minQueryLength={3}
      debounceMs={0} searchSource={source} onChangeQuery={q => record("edit [" + q + "]")}
      __queryEntries={q => { record("derive [" + q + "]"); return [{id:q, label:"Local [" + q + "]"}]; }} />
    <Typeahead label="Person" minQueryLength={3} searchSource={source} debounceMs={0} />
    <Tokenizer label="Tags" value={[]} hasCreate minQueryLength={3} searchSource={source} presentation="popover" />
    <BaseTypeahead aria-label="Focus results" minQueryLength={3} hasEntriesOnFocus searchSource={source}
      value={null} onChange={() => {}} debounceMs={0} />
    <BaseTypeahead aria-label="Debounced" minQueryLength={3} searchSource={source}
      value={null} onChange={() => {}} debounceMs={750} onChangeQuery={q => {
        record("debounce [" + q + "]");
        if (q === "W" || q === "stop") setTimeout(() => record("deadline"), 800);
      }} />
    <View onMouseEnter={() => alternate.set(true)}><Text>Replace removable source</Text></View>
    <Button label="Unmount idle field" onClick={() => { record("remove idle"); idleMounted.set(false); }} />
    {idleMounted() && <Typeahead label="Never opened" searchSource={idle} />}
    {mounted() && <BaseTypeahead aria-label="Removable" searchSource={alternate() ? replacement : source} minQueryLength={3}
      debounceMs={0} value={null} onChange={() => {}} onChangeQuery={q => {
        if (q === "!") { record("remove field"); mounted.set(false); }
      }} />}
    <View role="group" accessibilityLabel={"Trace: " + (log() || "Ready")}>
      <Text>{"Trace: " + (log() || "Ready")}</Text>
    </View>
  </View>;
}
mount(App);
