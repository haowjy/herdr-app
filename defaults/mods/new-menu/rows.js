// Rows other mods add to Herdr's menus with `menus` in their mod.json.
// mods/new-menu and mods/files each carry this same file: a mod can't import
// another mod's files.

import { exists, readdir, readFile } from "fs/promises";
import { appHome, callHandler, commands, openOverlay, run } from "herdr";

const MENUS = new Set(["new", "pane", "tab", "space", "files"]);
const TARGET_ARGS = new Set(["id", "pane", "space", "terminal", "target"]);
const isObject = (v) => v !== null && typeof v === "object" && !Array.isArray(v);

export async function has(dir, mod, file) {
  try {
    return await exists(`${dir}/${mod}/${file}`);
  } catch {
    return false;
  }
}

// The installed mods in name order, each with its parsed mod.json (null when
// it has none or it doesn't parse to an object).
export async function installed() {
  const dir = `${appHome()}/mods`;
  let names;
  try {
    names = (await readdir(dir)).filter((n) => !n.startsWith(".")).sort();
  } catch {
    return { dir, mods: [] };
  }
  const mods = [];
  for (const name of names) {
    let manifest = null;
    try {
      manifest = JSON.parse(await readFile(`${dir}/${name}/mod.json`, "utf8"));
    } catch {}
    mods.push({ name, manifest: isObject(manifest) ? manifest : null });
  }
  return { dir, mods };
}

// A Files row's `kind` ("file" or "dir") and `extensions` (["html", ...]),
// lowercased without dots; false when they're malformed.
function filters(p) {
  if (p.kind != null && p.kind !== "file" && p.kind !== "dir") return false;
  if (p.extensions == null) return { kind: p.kind ?? null, extensions: null };
  if (!Array.isArray(p.extensions) || !p.extensions.length || !p.extensions.every((e) => typeof e === "string" && e.replace(/^\./, "").trim())) return false;
  return { kind: p.kind ?? null, extensions: p.extensions.map((e) => e.replace(/^\./, "").toLowerCase()) };
}

// Whether a row shows for a Files `target` ({path, isDir}).
export function shows(row, target) {
  if (row.kind && row.kind !== (target.isDir ? "dir" : "file")) return false;
  if (!row.extensions) return true;
  const name = target.path.slice(target.path.lastIndexOf("/") + 1);
  return !target.isDir && name.includes(".") && row.extensions.includes(name.slice(name.lastIndexOf(".") + 1).toLowerCase());
}

// The shape the command palette accepts: an app command with its required
// arguments, or this mod's own `<mod>.<command>` with none. The command still
// checks its arguments and live targets when it runs.
function runnable(p, mod, known) {
  const args = p.args ?? {};
  if (!isObject(args)) return null;
  const c = known.get(p.command);
  if (c) {
    const names = c.args.map((a) => a.name);
    for (const [k, v] of Object.entries(args)) {
      if (!names.includes(k) || (TARGET_ARGS.has(k) && v != null && typeof v !== "string")) return null;
    }
    for (const { name, required } of c.args) {
      if (!required || (name === "name" && p.command.endsWith(".rename") && args.name == null)) continue;
      if (args[name] == null || (typeof args[name] === "string" && !args[name].trim())) return null;
    }
  } else {
    const at = p.command.indexOf(".");
    if (at < 1 || p.command.slice(0, at) !== mod || !p.command.slice(at + 1).trim() || Object.keys(args).length) return null;
  }
  return args;
}

// The rows for `menu` ("new", "pane", "tab", "space" or "files"), by mod
// name. A row that can't run is skipped.
export async function modRows(menu) {
  if (!MENUS.has(menu)) return [];
  const { dir, mods } = await installed();
  const names = mods.map((m) => m.name);
  const known = new Map(commands().map((c) => [c.name, c]));
  const rows = [];
  for (const { name: mod, manifest } of mods) {
    if (!Array.isArray(manifest?.menus)) continue;
    for (const p of manifest.menus) {
      if (!isObject(p) || p.menu !== menu || typeof p.title !== "string" || !p.title.trim()) continue;
      if (p.icon != null && (typeof p.icon !== "string" || !p.icon.trim())) continue;
      const only = filters(p);
      if (!only) continue;
      const row = { mod, title: p.title, icon: p.icon ?? null, ...(menu === "files" ? only : {}) };
      if (p.command === undefined) {
        // No command: the row calls this mod's row.js (`"handler": true`) or
        // opens this mod, sized by its own `overlay`. Either gets `args`, so a
        // mod with several rows can tell them apart.
        const args = p.args ?? {};
        if (!isObject(args) || (p.handler !== undefined && p.handler !== true)) continue;
        if (p.handler) {
          if (await has(dir, mod, "row.js")) rows.push({ ...row, args, handler: true });
          continue;
        }
        if (!await has(dir, mod, "main.js")) continue;
        rows.push({ ...row, args, overlay: isObject(manifest.overlay) ? manifest.overlay : {} });
        continue;
      }
      if (typeof p.command !== "string" || p.handler !== undefined) continue;
      const args = runnable(p, mod, known);
      if (!args) continue;
      if (p.command === "mod.open" && !(names.includes(args.name) && await has(dir, args.name, "main.js"))) continue;
      rows.push({ ...row, command: p.command, args });
    }
  }
  return rows;
}

// Runs a row picked in `menu` for `target` (what was right-clicked). A failing
// row.js shows its error as a toast (Herdr); callHandler rejects only a bad call.
export function runRow(row, menu, target) {
  if (row.command) run(row.command, row.args);
  else if (row.handler) callHandler(row.mod, "row", { menu, target, args: row.args }).catch((e) => console.error(`${row.mod}/row.js: ${e}`));
  else openOverlay({ kind: "dialog", ...row.overlay, mod: row.mod, props: { menu, target, args: row.args } });
}
