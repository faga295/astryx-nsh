import { mount, View } from "nsh";
import { CodeDiff } from "astryx-nsh";

const before = `export function fetchUser(id: string) {
  return fetch(\`/api/users/\${id}\`).then((res) => res.json());
}`;

const after = `export async function fetchUser(id: string): Promise<User> {
  const res = await fetch(\`/api/users/\${id}\`);
  if (!res.ok) throw new Error(\`HTTP \${res.status}\`);
  return res.json();
}`;

mount(() => (
  <View class="p-6">
    <CodeDiff
      source={{ before, after, path: "useUser.ts" }}
      language="typescript"
      viewMode="split"
      hasLineNumbers
      collapsible
    />
  </View>
));
