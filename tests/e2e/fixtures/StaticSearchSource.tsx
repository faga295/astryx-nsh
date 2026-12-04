import { mount, signal, Text, View } from "nsh";
import { BaseTypeahead, createStaticSource, Typeahead, TypeaheadItem, TypeaheadResultList, Tokenizer,
  type CreateStaticSourceOptions, type SearchableItem, type TokenizerChange } from "astryx-nsh";
import * as typeahead from "astryx-nsh/Typeahead";
import { Tokenizer as SubpathTokenizer, type TokenizerSize, type TokenizerStatus,
  type TokenizerStatusType } from "astryx-nsh/Tokenizer";

interface Member extends SearchableItem { aliases: string[] }
const ada = { id: "ada", label: "Ada", aliases: ["Analyst"] };
const sam = { id: "sam", label: "Sam", aliases: ["Engineer"] };
const items = [ada, sam];
const keywordsRead: Member[] = [];
const options: CreateStaticSourceOptions<Member> = {
  keywords: item => { keywordsRead.push(item); return item.aliases; },
};
const source = createStaticSource(items, options);
const size: TokenizerSize = "sm";
const severity: TokenizerStatusType = "success";
const status: TokenizerStatus = { type: severity };

function App() {
  const selected = signal<Member[]>([]);
  const result = signal("");
  const single = signal<Member | null>(null);
  const {search, bootstrap} = source;
  const namesOnly = createStaticSource(items);
  const missing = namesOnly.search("Analyst");
  // Static sources return synchronously. Exercise the same functions after extraction.
  const blank = search("\uFEFF  ");
  const byLabel = search(" aDA ");
  const shortCircuit = keywordsRead.length === 1 && keywordsRead[0] === sam;
  const byAlias = search("eNgI");
  const later = { id: "lin", label: "Samantha", aliases: [] };
  items.push(later);
  const subsequent = search("sam");
  if (!Array.isArray(missing) || missing.length !== 0 ||
      typeahead.createStaticSource !== createStaticSource || typeahead.BaseTypeahead !== BaseTypeahead ||
      typeahead.Typeahead !== Typeahead || typeahead.TypeaheadItem !== TypeaheadItem ||
      SubpathTokenizer !== Tokenizer || bootstrap() !== items || blank !== items ||
      !Array.isArray(byLabel) || byLabel[0] !== ada || !shortCircuit ||
      !Array.isArray(byAlias) || byAlias.length !== 1 || byAlias[0] !== sam ||
      !Array.isArray(subsequent) || subsequent[0] !== sam || subsequent[1] !== later) {
    throw Error("Static search lost its options, matching order or input identity");
  }
  function change(next: Member[], detail: TokenizerChange<Member>) {
    if (detail.type !== "reorder" && (detail.item !== sam || next.some(item => item !== sam)))
      throw Error("Tokenizer replaced the selected source item");
    selected.set(next);
    if (detail.type !== "reorder") result.set(detail.type + " " + detail.item.aliases[0]);
  }
  return <View><Text>Static source ready</Text><Tokenizer<Member> label="Member" size={size}
    status={status} presentation="popover" value={selected()} searchSource={source}
    debounceMs={0} onChange={change} renderToken={item => <Text>{"Selected " + item.aliases[0]}</Text>} /><Text>{result()}</Text>
    <Typeahead<Member> label="Owner" value={single()} onChange={item => {
      if (item !== null && item !== ada) throw Error("Typeahead replaced the selected source item");
      single.set(item);
    }}
      menu={{role: "listbox", listbox: <View role="group" accessibilityLabel="Member matches"><TypeaheadResultList /></View>,
        render: ({listbox}) => listbox}}
      renderItem={item => <TypeaheadItem<Member> item={item} description={item.aliases.join(", ")} />}
      debounceMs={0} searchSource={source} />
    <Text>{"Owner alias: " + (single()?.aliases[0] ?? "none")}</Text></View>;
}
mount(App);
