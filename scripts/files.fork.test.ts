import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";

const source = await readFile(new URL("../defaults/mods/files/main.js", import.meta.url), "utf8");

test("Files offers a clicked file to link handlers and previews it only when none takes it", async () => {
  // A failed handler resolves true (Herdr showed it); a rejection is a bad call, so Files previews.
  for (const [answer, previewed] of [[false, true], [true, false], [new Error("offerFile needs an absolute path"), true]] as const) {
    const reads: string[] = [], offers: unknown[] = [];
    const Files = new Function("View", "readTextFile", "offerFile", `${source.replace(/^import .*;$/gm, "").replace("export default class", "class")}; return Files;`)(
      class {}, async (path: string) => { reads.push(path); return "text"; },
      async (path: string, options: unknown) => { offers.push([path, options]); if (answer instanceof Error) throw answer; return answer; },
    );
    const files = new Files();
    const error = console.error;
    console.error = () => {};
    Object.assign(files, { root: "/repo", on: "box", context: {} });
    files.current = () => true;
    const pending: Promise<void>[] = [];
    const cx = { notify() {}, spawn: (f: (cx: unknown) => Promise<void>) => { pending.push(f(cx)); } };
    files.open("docs/a.md", cx);
    while (pending.length) await pending.shift();
    console.error = error;
    expect(offers).toEqual([["/repo/docs/a.md", { on: "box", cwd: "/repo" }]]);
    expect(files.file ?? null).toBe(previewed ? "docs/a.md" : null);
    expect(reads).toEqual(previewed ? ["/repo/docs/a.md"] : []);
  }
});

test("Files keeps only the latest click, whatever order handlers answer in", async () => {
  const answers = new Map<string, (taken: boolean) => void>();
  const Files = new Function("View", "readTextFile", "offerFile", `${source.replace(/^import .*;$/gm, "").replace("export default class", "class")}; return Files;`)(
    class {}, async () => "text", (path: string) => new Promise(resolve => answers.set(path, resolve)),
  );
  const files = new Files();
  Object.assign(files, { root: "/repo", on: null, context: {} });
  files.current = () => true;
  const pending: Promise<void>[] = [];
  const cx = { notify() {}, spawn: (f: (cx: unknown) => Promise<void>) => { pending.push(f(cx)); } };
  const settle = async () => { while (pending.length) await pending.shift(); };
  // Lets answered offers finish while others still wait.
  const tick = () => new Promise(resolve => setTimeout(resolve, 0));

  files.open("a.md", cx);
  files.open("b.md", cx);
  answers.get("/repo/b.md")!(false);
  answers.get("/repo/a.md")!(false);
  await settle();
  expect(files.file).toBe("b.md");

  // The newer click wins even when the older one answers first.
  files.open("a.md", cx);
  files.open("b.md", cx);
  answers.get("/repo/a.md")!(false);
  await tick();
  answers.get("/repo/b.md")!(false);
  await settle();
  expect(files.file).toBe("b.md");

  // A newer click a handler took stops an older one's late preview.
  files.show(null);
  files.open("a.md", cx);
  files.open("b.md", cx);
  answers.get("/repo/b.md")!(true);
  await tick();
  answers.get("/repo/a.md")!(false);
  await settle();
  expect(files.file).toBe(null);

  files.open("c.md", cx);
  files.show(null);
  answers.get("/repo/c.md")!(false);
  await settle();
  expect(files.file).toBe(null);
});
