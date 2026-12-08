// What other mods add to Files: right-click rows (`menus` rows with
// `"menu": "files"`) and paste (`"paste_handler": true` and paste.js).
import { div, svg } from "gpui-kit";
import { h_flex, v_flex } from "gpui-base";
import { callHandler, closeOverlay, openOverlay, props, theme, watchFolder } from "herdr";
import { has, installed, modRows, runRow, shows } from "./rows.js";

const pasteKey = e => !e.is_held && (e.keystroke === "ctrl-v" || e.keystroke === "cmd-v" || e.keystroke === "ctrl-shift-v");

const under = (root, path) => `${root.endsWith("/") ? root : root + "/"}${path}`;

// `files.pasteMods`: the mods that handle a paste into Files (`"paste_handler":
// true` and a paste.js), in name order. Read once, then again only when
// something under mods/ changes, so a click costs no disk reads. Files takes
// the keyboard on a click only while there is one.
export function watchPasteMods(files, cx) {
  files.pasteMods = [];
  cx.spawn(async () => {
    for (;;) {
      const { dir, mods } = await installed();
      const found = [];
      for (const m of mods) if (m.manifest?.paste_handler === true && await has(dir, m.name, "paste.js")) found.push(m.name);
      files.pasteMods = found;
      // [] when the watch is cancelled: this Files copy closed.
      if (!(await watchFolder(dir)).length) return;
    }
  });
}

// Offers a paste into `dir` on machine `on` to `mods` in order: false when every
// one passed, else true or the absolute path of the file the handler made.
async function paste(mods, dir, on) {
  for (const mod of mods) {
    const answer = await callHandler(mod, "paste", { dir, on });
    if (answer !== false) return answer;
  }
  return false;
}

// A paste key while Files has the keyboard goes to those mods with the folder
// the header names; Files then shows and highlights the file a handler answers with.
export function onKeyDown(files, e, cx) {
  if (!pasteKey(e) || !files.pasteMods?.length) return;
  cx.stop_propagation();
  const context = files.context, root = context?.cwd;
  if (!root) return;
  cx.spawn(async cx => {
    const made = await paste(files.pasteMods, root, context.on).catch(e => { console.error(`paste: ${e}`); return false; });
    if (!made || !files.current(context)) return;
    if (typeof made === "string" && made.startsWith(under(root, ""))) {
      const parts = made.slice(under(root, "").length).split("/");
      for (let i = 1; i < parts.length; i++) {
        const folder = parts.slice(0, i).join("/");
        if (!files.folders.has(folder)) files.toggle(folder, cx);
      }
      files.selected = parts.join("/");
    }
    context.catchUp = true;
    files.refreshIfDue(cx);
    cx.notify();
  });
}

// The right-click popup for a Files row; nothing opens when no row applies.
export async function openRows(target) {
  const rows = (await modRows("files")).filter(row => shows(row, target));
  if (rows.length) openOverlay({ mod: "files", kind: "popup", width: 230, props: { menu: "files", rows, target } });
}

// Files opened as that popup (`props().menu`). ↑/↓ move, Enter runs, Esc closes.
export class RowsMenu {
  constructor(cx) {
    this.at = 0;
    this.handle = cx.focus_handle();
    this.handle.focus();
  }

  choose(row) {
    const p = props();
    closeOverlay(p.overlay);
    runRow(row, "files", p.target);
  }

  render() {
    const t = theme(), { rows } = props();
    return v_flex().id("files-rows").track_focus(this.handle).w_full().min_h(0).p(5).bg(t.popover).text_size(12.8)
      .on_key_down((e, cx) => {
        if (e.key === "down") this.at = (this.at + 1) % rows.length;
        else if (e.key === "up") this.at = (this.at + rows.length - 1) % rows.length;
        else if (e.key === "enter") return this.choose(rows[this.at]);
        else return;
        cx.notify();
      })
      .children(rows.map((row, i) => h_flex().id(`row-${i}`).h(31).flex_none().px(8).gap(9).rounded(7).items_center().text_color(t.foreground)
        .when(i === this.at, el => el.bg(t.selected)).hover(s => s.bg(t.hover))
        .on_click(() => this.choose(row))
        .child(row.icon ? svg(row.icon).size(14).flex_none().text_color(t.muted) : div().w(14).flex_none())
        .child(div().flex_1().min_w(0).truncate().child(row.title))));
  }
}
