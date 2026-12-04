import {mount, Text} from "nsh";
import {toSearchFilters, type PowerSearchConfig, type TableFilterState} from "astryx-nsh";
import {toSearchFilters as fromTable, type TableFilterFieldRef} from "astryx-nsh/Table";

function verify() {
  function check(condition: boolean, message: string) {
    if (!condition) throw Error(message);
  }
  const entries: [string, string | number | string[]][] = [
    ["string", ""], ["integer", 0], ["float", -1.5], ["enum", "A"], ["enum_list", []],
    ["date_absolute", "1969-12-31T23:59:59.500Z"], ["time", "03:40"],
    ["string_list", ["a", "b"]], ["entity_list", ["42", "19"]],
  ];
  const filters: TableFilterState = Object.fromEntries(entries);
  const columns = entries.map(([key]) => ({key, filter: key}));
  const config: PowerSearchConfig = {name: "projects", fields: entries.map(([key]) => ({
    key, label: key, defaultOperator: "match",
    operators: [{key: "ignore", value: {type: "custom"}}, {key: "match", value: {type: key}}],
  }))};
  check(toSearchFilters === fromTable, "root and subpath must export the same function");
  const actual = toSearchFilters<{id: number}>(filters, columns, config);
  check(actual.map(row => row.field).join() === columns.map(col => col.key).join(), "column order");
  for (const [i, [key, value]] of entries.entries()) {
    const result = actual[i];
    check(result.operator === "match" && result.value.type === key, "default operator for " + key);
    if (key === "date_absolute") check(result.value.unixSeconds === -1, "seconds before epoch");
    else if (key === "entity_list") {
      check(JSON.stringify(result.value.value) === JSON.stringify([{id:"42",label:"42"},{id:"19",label:"19"}]), "entity labels and order");
    } else check(Object.is(result.value.value, value), "original value for " + key);
  }
  const by = (operator: string): TableFilterFieldRef => ({field: "string", operator});
  check(fromTable(filters, [{key:"string", filter:by("missing")}, {key:"string", filter:by("ignore")},
    {key:"float", filter:"string"}, {key:"missing", filter:"string"}, {key:"string", filter:"absent"}], config).length === 0, "unmatched filters");
  const invalid = fromTable({date_absolute:"bad date"}, columns, config);
  check(invalid.length === 1 && Number.isNaN(invalid[0].value.unixSeconds), "invalid date");
  const first = {name:"first", fields:[{key:"number",label:"n",operators:[{key:"equals",value:{type:"float"}}]}]};
  const numeric = fromTable({x:Infinity}, [{key:"x",filter:"number"}], first);
  check(numeric[0].operator === "equals" && numeric[0].value.value === Infinity, "first operator and non-finite number");
  const emptyKey: PowerSearchConfig = {name: "empty", fields: [{key:"", label:"Empty field",
    operators:[{key:"first", value:{type:"string"}}]}]};
  check(fromTable({x:"ok"}, [{key:"x",filter:""}, {key:"x",filter:{field:""}}], emptyKey).length === 1, "empty field name");
  const sparse = new Array<string>(3);
  sparse[1] = "middle";
  const entities = fromTable({entity_list:sparse}, columns, config)[0].value.value;
  check(Array.isArray(entities) && entities.length === 3 && !(0 in entities) && entities[1].id === "middle" && !(2 in entities), "sparse entity list");
  for (const type of ["nested", "empty", "date_relative", "date_range", "custom"]) {
    const unsupported = {name:"other", fields:[{key:"x",label:"X",operators:[{key:"is",value:{type}}]}]};
    check(fromTable({x:"skip"}, [{key:"x",filter:"x"}], unsupported).length === 0, type);
  }
  return "Table filter conversion passed";
}

mount(() => <Text>{verify()}</Text>);
