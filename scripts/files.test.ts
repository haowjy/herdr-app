import { test, expect } from "bun:test";
import { readFile, mkdtemp, mkdir, writeFile, rm, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

const source = await readFile(new URL("../defaults/mods/files/main.js", import.meta.url), "utf8");
const directorySource = source.slice(source.indexOf("async function directory("), source.indexOf("\nexport default class"));
const loadDirectory = (exec: Function, platform: string, settings = {}) => new Function("exec", "window", "settings", `${directorySource}; return directory;`)(exec, () => ({ platform }), () => settings);
const directory = loadDirectory(
  async (command: string, args: string[]) => {
    // Hidden like the app's spawns: a visible console would give PowerShell UTF-8 and hide code page bugs.
    const p = Bun.spawn([command, ...args], { stdout: "pipe", stderr: "pipe", windowsHide: true });
    const [code, stdout, stderr] = await Promise.all([p.exited, new Response(p.stdout).text(), new Response(p.stderr).text()]);
    return { code, stdout, stderr };
  },
  process.platform === "win32" ? "windows" : process.platform,
);

test("Files previews guest files under / without constructing a UNC path", async () => {
  const reads: string[] = [];
  const Files = new Function("View", "readTextFile", `${source.replace(/^import .*;$/gm, "").replace("export default class", "class")}; return Files;`)(
    class {}, async (path: string) => { reads.push(path); return null; },
  );
  const files = new Files();
  files.root = "/";
  files.current = () => true;
  let pending: Promise<void> | undefined;
  files.show("etc/hosts", { spawn: (f: (cx: { notify(): void }) => Promise<void>) => { pending = f({ notify() {} }); } });
  await pending;
  expect(reads).toEqual(["/etc/hosts"]);
});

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

test("Files retries a remote Windows directory with PowerShell on that machine", async () => {
  const calls: { command: string; args: string[]; on: string }[] = [];
  const list = loadDirectory(async (command: string, args: string[], options: { on: string }) => {
    calls.push({ command, args, on: options.on });
    if (command === "sh") throw new Error("herdr.exec: cannot start sh: program not found");
    return { code: 0, stdout: '{"name":"中文.txt","dir":false}', stderr: "" };
  }, "linux");
  const path = "C:/O’Brien's $folder";
  expect(await list(path, "winvm")).toEqual([{ name: "中文.txt", dir: false }]);
  expect(calls.map(c => [c.command, c.on])).toEqual([["sh", "winvm"], ["powershell", "winvm"]]);
  expect(calls[0].args.at(-1)).toBe(path);
  expect(calls[1].args.at(-1)).toContain("'C:/O’’Brien''s $folder'");
  expect(calls[1].args.at(-1)).toContain("[Console]::OutputEncoding");
});

test("Files does not mask remote command failures with PowerShell", async () => {
  for (const failure of [new Error("connection lost"), new Error("cannot start sh: permission denied"), { code: 1, stdout: "", stderr: "folder denied" }]) {
    const calls: string[] = [];
    const list = loadDirectory(async (command: string) => {
      calls.push(command);
      if (failure instanceof Error) throw failure;
      return failure;
    }, "linux");
    await expect(list("/folder", "linuxvm")).rejects.toThrow(failure instanceof Error ? failure.message : failure.stderr);
    expect(calls).toEqual(["sh"]);
  }
});

test("Files keeps remote POSIX directory listings on sh", async () => {
  const calls: string[] = [];
  const list = loadDirectory(async (command: string) => {
    calls.push(command);
    return { code: 0, stdout: "d\0folder\0f\0file.txt\0", stderr: "" };
  }, "windows");
  expect(await list("/folder", "linuxvm")).toEqual([{ name: "folder", dir: true }, { name: "file.txt", dir: false }]);
  expect(calls).toEqual(["sh"]);
});

test("Files lists literal folder names, not shell expressions", async () => {
  const root = await mkdtemp(join(process.platform === "linux" ? "/var/tmp" : tmpdir(), "herdr-files-"));
  try {
    for (const name of ["Test Folder (ACME)", "O'Brien $folder; (ACME)", "O’Brien ‘quoted’ ‚low‛"]) {
      const folder = join(root, name);
      await mkdir(join(folder, "child"), { recursive: true });
      await writeFile(join(folder, "hello.txt"), "hello");
      const entries = await directory(folder, null);
      expect(entries.sort((a: { name: string }, b: { name: string }) => a.name.localeCompare(b.name))).toEqual([
        { name: "child", dir: true }, { name: "hello.txt", dir: false },
      ]);
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("Files preserves Unicode names when listing and expanding folders", async () => {
  const root = await mkdtemp(join(tmpdir(), "herdr-files-unicode-"));
  try {
    const folder = "中文目录 O'Brien (测试)", file = "项目说明.txt", child = "子文件.txt";
    await mkdir(join(root, folder));
    await writeFile(join(root, file), "hello");
    await writeFile(join(root, folder, child), "hello");
    const entries = await directory(root, null);
    expect(entries).toHaveLength(2);
    expect(entries).toContainEqual({ name: folder, dir: true });
    expect(entries).toContainEqual({ name: file, dir: false });
    expect(await directory(join(root, folder), null)).toEqual([{ name: child, dir: false }]);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("Files follows directory links one level at a time", async () => {
  const root = await mkdtemp(join(tmpdir(), "herdr-files-links-"));
  try {
    const target = join(root, "versions");
    await mkdir(target);
    for (let minor = 1; minor <= 9; minor++) {
      await mkdir(join(target, `0.${minor}.0`));
    }
    await writeFile(join(target, "0.9.0", "STORY.md"), "story preview");
    await mkdir(join(root, ".hidden"));
    await writeFile(join(root, "ordinary.txt"), "ordinary");
    await symlink("versions", join(root, ".kb"), "dir");
    if (process.platform === "win32") await symlink(target, join(root, "junction"), "junction");
    await symlink(join(root, "ordinary.txt"), join(root, "file-link"), "file");
    await symlink(join(root, "missing"), join(root, "dangling"), "dir");
    // A cycle must be listed without recursively walking it.
    await symlink(target, join(target, "loop"), "dir");

    const entries = await directory(root, null);
    expect(entries).toHaveLength(process.platform === "win32" ? 7 : 6);
    if (process.platform === "win32") expect(entries).toContainEqual({ name: "junction", dir: true });
    expect(entries).toContainEqual({ name: ".kb", dir: true });
    expect(entries).toContainEqual({ name: "versions", dir: true });
    expect(entries).toContainEqual({ name: ".hidden", dir: true });
    expect(entries).toContainEqual({ name: "ordinary.txt", dir: false });
    expect(entries).toContainEqual({ name: "file-link", dir: false });
    expect(entries).toContainEqual({ name: "dangling", dir: false });
    const versions = await directory(join(root, ".kb"), null);
    expect(versions).toHaveLength(10);
    for (let minor = 1; minor <= 9; minor++) {
      expect(versions).toContainEqual({ name: `0.${minor}.0`, dir: true });
    }
    expect(versions).toContainEqual({ name: "loop", dir: true });
    expect(await directory(join(root, ".kb", "0.9.0"), null)).toEqual([{ name: "STORY.md", dir: false }]);
    expect(await readFile(join(root, ".kb", "0.9.0", "STORY.md"), "utf8")).toBe("story preview");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("Files uses guest shell only for WSL or remote folders on Windows", async () => {
  for (const [platform, wsl, on, command] of [
    ["windows", null, null, "powershell"],
    ["windows", "Ubuntu", null, "sh"],
    ["windows", null, "remote", "sh"],
    ["linux", null, null, "sh"],
    ["macos", null, null, "sh"],
  ]) {
    const calls: [string, string[], unknown][] = [];
    const list = loadDirectory(
      async (name: string, args: string[], options: unknown) => {
        calls.push([name, args, options]);
        return { code: 0, stdout: name === "sh" ? "f\0note.txt\0" : '[{"name":"note.txt","dir":false}]', stderr: "" };
      }, platform as string, { wsl },
    );
    const path = "/home/O'Brien [literal]/中文";
    expect(await list(path, on)).toEqual([{ name: "note.txt", dir: false }]);
    expect(calls[0][0]).toBe(command);
    if (command === "sh") {
      expect(calls[0][1].at(-1)).toBe(path);
      expect(calls[0][2]).toEqual({ on });
    }
  }
});
