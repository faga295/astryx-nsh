import { open } from "nsh/test";

export function openExample(options?: Parameters<typeof open>[1]) {
  // NSH resolves open() from the launcher in <example>/.nsh/<scratch>/.
  return open("../..", options);
}
