import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";

// Exercise what a row mods add to Herdr's menus does when it's picked.
const source = await readFile(new URL("../defaults/mods/new-menu/rows.js", import.meta.url), "utf8");
const home = "/home/app";
const disk: Record<string, string> = {
  [`${home}/mods/checkout/main.js`]: "",
  [`${home}/mods/checkout/mod.json`]: JSON.stringify({
    overlay: { width: 460, height: 280 },
    menus: [
      { menu: "new", title: "Open palette", command: "app.palette" },
      { menu: "new", title: "New checkout", args: { from: "new" } },
      { menu: "new", title: "Bad args", args: "new" },
    ],
  }),
};
const calls: unknown[][] = [];
const values = {
  appHome: () => home,
  commands: () => [{ name: "app.palette", args: [] }],
  readdir: async () => ["checkout"],
  exists: async (path: string) => path in disk,
  readFile: async (path: string) => disk[path],
  run: (...args: unknown[]) => calls.push(["run", ...args]),
  openOverlay: (...args: unknown[]) => calls.push(["openOverlay", ...args]),
};
const body = source.replace(/^import .*;\n/gm, "").replace(/^export /gm, "");
const { modRows, runRow } = new Function(...Object.keys(values), `${body}\nreturn { modRows, runRow };`)(...Object.values(values));

test("a menu row runs its command or opens its mod with its args", async () => {
  const rows = await modRows("new");
  expect(rows.map((r: { title: string }) => r.title)).toEqual(["Open palette", "New checkout"]);
  for (const row of rows) runRow(row, "new", { space: "s1", folder: "/repo" });
  expect(calls).toEqual([
    ["run", "app.palette", {}],
    ["openOverlay", {
      kind: "dialog", width: 460, height: 280, mod: "checkout",
      props: { menu: "new", target: { space: "s1", folder: "/repo" }, args: { from: "new" } },
    }],
  ]);
});
