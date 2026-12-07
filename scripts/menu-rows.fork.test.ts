import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";

// Exercise what a row mods add to Herdr's menus does when it's picked.
const source = await readFile(new URL("../defaults/mods/new-menu/rows.js", import.meta.url), "utf8");
const filesCopy = await readFile(new URL("../defaults/mods/files/rows.js", import.meta.url), "utf8");
const home = "/home/app";
const disk: Record<string, string> = {
  [`${home}/mods/checkout/main.js`]: "",
  [`${home}/mods/checkout/mod.json`]: JSON.stringify({
    overlay: { width: 460, height: 280 },
    menus: [
      { menu: "new", title: "Open palette", command: "app.palette" },
      { menu: "new", title: "New checkout", args: { from: "new" } },
      { menu: "new", title: "Bad args", args: "new" },
      { menu: "new", title: "Act now", handler: true },
      { menu: "new", title: "Handler and command", handler: true, command: "app.palette" },
      { menu: "files", title: "Copy path", handler: true },
      { menu: "files", title: "Open folder", kind: "dir", handler: true },
      { menu: "files", title: "Open in browser", extensions: [".HTML", "htm"], handler: true },
      { menu: "files", title: "Bad kind", kind: "link", handler: true },
    ],
  }),
  [`${home}/mods/checkout/row.js`]: "",
  [`${home}/mods/viewless/mod.json`]: JSON.stringify({ menus: [{ menu: "new", title: "No row.js", handler: true }] }),
};
const calls: unknown[][] = [];
const values = {
  appHome: () => home,
  commands: () => [{ name: "app.palette", args: [] }],
  readdir: async () => ["checkout", "viewless"],
  exists: async (path: string) => path in disk,
  readFile: async (path: string) => disk[path],
  run: (...args: unknown[]) => calls.push(["run", ...args]),
  openOverlay: (...args: unknown[]) => calls.push(["openOverlay", ...args]),
  callHandler: async (...args: unknown[]) => { calls.push(["callHandler", ...args]); return true; },
};
const body = source.replace(/^import .*;\n/gm, "").replace(/^export /gm, "");
const { modRows, runRow, shows } = new Function(...Object.keys(values), `${body}\nreturn { modRows, runRow, shows };`)(...Object.values(values));

test("new-menu and files carry the same rows.js", () => {
  expect(filesCopy).toBe(source);
});

test("a menu row runs its command or opens its mod with its args", async () => {
  const rows = await modRows("new");
  expect(rows.map((r: { title: string }) => r.title)).toEqual(["Open palette", "New checkout", "Act now"]);
  for (const row of rows) runRow(row, "new", { space: "s1", folder: "/repo" });
  expect(calls).toEqual([
    ["run", "app.palette", {}],
    ["openOverlay", {
      kind: "dialog", width: 460, height: 280, mod: "checkout",
      props: { menu: "new", target: { space: "s1", folder: "/repo" }, args: { from: "new" } },
    }],
    ["callHandler", "checkout", "row", { menu: "new", target: { space: "s1", folder: "/repo" }, args: {} }],
  ]);
});

test("a Files row shows only for the kind and extensions it names", async () => {
  const rows = await modRows("files");
  const titles = (target: { path: string; isDir: boolean }) => rows.filter((r: object) => shows(r, target)).map((r: { title: string }) => r.title);
  expect(titles({ path: "/repo/docs", isDir: true })).toEqual(["Copy path", "Open folder"]);
  expect(titles({ path: "/repo/a.md", isDir: false })).toEqual(["Copy path"]);
  expect(titles({ path: "/repo/Page.Html", isDir: false })).toEqual(["Copy path", "Open in browser"]);
  expect(titles({ path: "/repo/html", isDir: false })).toEqual(["Copy path"]);
});
