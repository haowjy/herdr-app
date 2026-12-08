
## This build's additions

This Herdr build adds the features below. Where the sections above say
otherwise, this section is right for this build.

### Link handlers run on every layout

Every installed mod with link rules handles links on every layout, the
shipped ones included; Herdr writes nothing into the layout for it. A
layout's root `link_handlers` orders them: the mods it names come first, in
its order, and the other installed handlers follow in name order.
`"!my-viewer"` there turns one off on that layout. Clone a shipped layout to
change its order. Earlier versions wrote each new handler into a personal
layout's list, so deleting it from the list turned it off; now a handler
deleted from the list comes back until the list says `"!name"`.

The same handlers get file clicks in the Files panel, before the panel
previews the file. In a terminal click, `source.mod` is null.

### Files clicks: `offerFile`

A click on a file in the Files panel goes to the link handlers first,
through `offerFile(path, {on, cwd})` from `"herdr"`: Herdr resolves the
absolute path as it would a clicked terminal path on that machine (a WSL
guest path stays a Linux path), and the source has `terminal: null`,
`mod: "files"`, the panel's machine and folder, and the focused pane, tab
and space. The panel previews the file only when every handler passes or
none matches. Check `source.terminal` before using it. A mod of your own can
offer files the same way: `offerFile` resolves true when a handler took the
file or failed (Herdr has shown the error), and false when the caller should
open it itself; it rejects only when the path isn't absolute.

### Rows in menus: `menus` in `mod.json`

`"menus"` in `mod.json` adds rows to Herdr's menus each time one opens:
`"menu": "new"` for the tab bar's + menu (after Herdr's own rows, below a
line) and `"menu": "files"` for the right-click menu on a row of the Files
panel. Each row has a `title`; `icon` is an optional SVG path such as
`"mods/<name>/icon.svg"`. What a picked row does depends on its kind:

- `command`: runs that command with `args`, checked like a palette entry.
  Its `args` are fixed, so it can't act on what was right-clicked.
- `"handler": true`: calls this mod's `row.js` export
  `handleRow({menu, target, args})`, whether or not the mod is on screen; no
  window opens. Return `"handled"` (or `"pass"`). Use it for a row that acts
  on its target at once (copy a path, open a pane). A handler that throws or
  takes over 30 seconds shows a toast.
- Neither: opens this mod as an overlay, sized by its `mod.json`
  `"overlay"` (a dialog unless that says otherwise), with `props()` =
  `{menu, target, args, overlay}`.

`args` is the row's optional `args` object (`{}` if absent), so a mod with
several rows can tell which one was picked. `target` is what the menu is
for: in `new`, `{space, folder}` (the active space and the focused pane's
folder); in `files`, `{path, on, dir, isDir}` (the clicked row's absolute
path on machine `on`, null for this one; `dir` the folder the Files header
names; whether it is a folder). A `files` row can show for some rows only:
`"kind": "file"` or `"dir"`, and `"extensions": ["html", "htm"]` (files
whose name ends in one, any case). With no row for the clicked item,
right-click does nothing. For example:

```json
{
  "place": "none",
  "overlay": { "kind": "dialog", "width": 460, "height": 280 },
  "menus": [
    { "menu": "new", "title": "New checkout…", "icon": "mods/my-checkout/icon.svg" },
    { "menu": "new", "title": "Open the palette", "command": "app.palette" },
    { "menu": "files", "title": "Copy path", "handler": true, "args": { "do": "copy" } },
    { "menu": "files", "title": "Open in viewer", "kind": "dir", "handler": true, "args": { "do": "open" } }
  ]
}
```

```js
// row.js
import { exec, run } from "herdr";
export async function handleRow({ target, args }) {
  if (args.do === "copy") await exec("sh", ["-c", 'printf %s "$1" | pbcopy', "copy", target.path]);
  else run("pane.split", { direction: "right", mod: "my-viewer", props: { dir: target.path, on: target.on } });
  return "handled";
}
```

A handler is a plain function with no view context (`cx`), so it has no
`cx.write_to_clipboard`: reach the clipboard with a program you run with
`exec` (`pbcopy` here, on macOS).

A folder in Files expands on a single click and has no double-click; a mod
that opens folders adds a `"kind": "dir"` row like the one above.

Malformed rows are skipped without a warning: an unknown `menu`, a missing
or blank `title`, a blank `icon`, `args` that isn't an object, `handler`
that isn't `true` or comes with a `command`, a `kind` other than `file` or
`dir`, `extensions` that isn't a list of names, a command that isn't an app
command with its required arguments or this mod's own `<mod>.<command>`,
`mod.open` of a mod that isn't there, a handler row in a mod without
`row.js`, or an overlay row in a mod without `main.js`. If a row doesn't
show, check it against these. A mod can't remove or reorder Herdr's rows.

### Paste into Files: `"paste_handler": true`

Click the Files panel and press Ctrl-V, Ctrl-Shift-V or Cmd-V on macOS: with
`"paste_handler": true` in its `mod.json`, a mod's `paste.js` export
`handlePaste({dir, on})` gets the paste. `dir` is the folder the Files header
names (the root of the list, even with folders below it open), on machine
`on` (null for this one). Herdr reads no clipboard for it: read it yourself
(with a program you run with `exec`: a handler has no `cx`). Return `"pass"` to let
the next mod try (mods go in name order), `"handled"`, or the absolute path
of the file you saved: Files opens the folders down to it and highlights it.
A handler that throws or takes over 10 minutes shows a toast and stops the
paste; give a long `exec` its own `timeout` (it defaults to 30 seconds).
For example:

```js
// paste.js
import { exec } from "herdr";
export async function handlePaste({ dir, on }) {
  const r = await exec("python3", ["/path/to/save-clipboard.py", dir, on ?? ""], { timeout: 600000 });
  return r.code === 0 && r.stdout.trim() ? r.stdout.trim() : "pass";
}
```

Files takes the keyboard on a click only while an installed mod declares a
paste handler and has a `paste.js` (Files rereads this when `mods/`
changes); otherwise a click in Files leaves the keyboard with the pane, as
before. Terminal paste is unchanged: the paste key reaches Files only
while Files has the keyboard.

### File metadata and byte ranges

From `"fs/promises"`: `fs.stat(path)` gives `size`, `mtimeMs`, `isFile()`
and `isDirectory()` without reading the file, and
`fs.readFile(path, { position, length })` reads a byte range as bytes, e.g.
a large file's first 64 KiB. With `encoding: "utf8"` the range itself must
be valid UTF-8, and one that cuts a character rejects.

### Blocks a mod adds to layouts: `"blocks"` in `mod.json`

`"blocks"` in `mod.json` adds blocks to every layout that has their target
node, Herdr's own included, without changing any layout file. Each entry
names the node to add to (`in`: a row, column or stack), where (`before` or
`after` a child's id, else at the end) and the `block`, which shows a mod.
Its id becomes `<mod>:<id>`, so `layout.select {stack: "panel-body", child:
"my-mod:doc"}` selects it and clicks on it are kept like any other. For
example, a document view in the side panel that keeps the Files button lit,
and notes under the agents list:

```json
{
  "place": "none",
  "blocks": [
    { "in": "panel-body", "after": "files", "tab": "files",
      "block": { "id": "doc", "type": "block", "content": { "mod": "my-mod", "props": { "panel": true } } } },
    { "in": "sidebar-lists", "after": "agents",
      "block": { "id": "notes", "type": "block", "min": 32, "size": { "weight": 1 }, "content": { "mod": "my-mod" } } }
  ]
}
```

- In `panel-body`, `"tab": "files"` makes the block part of the Files panel:
  the tab bars (`sheet-tabs`, `tabs`) light Files while it shows, and a space
  switch shows Files' own list. `"button": {"label", "icon"}` (an SVG in the
  mod's folder) gives the block a tab-bar button of its own after Files and
  Changes, remembered per space like them.
- Blocks show while the mod is installed and go with it: removing the mod
  gives every layout back as it was. A block can't be moved out of its place
  by editing the layout; hide it with `layout.hide {id}` (a click, kept).
- `layout()` marks each added block with `added: {mod, tab?, button?}`.
  `layout.set` leaves marked blocks out of the file and Herdr adds them again,
  so pass `layout()`'s tree back as usual.
- A target or sibling the shown layout doesn't have is reported in
  `herdr-app status` (a missing sibling puts the block at the end). A
  malformed `blocks` list, or a `mod.json` Herdr can't read or parse, is
  reported there too, and the mod keeps the blocks it had.
- `place` is different: the first time a personal layout shows after Herdr
  sees a mod, it docks one copy into that layout file, and from then on the
  layout owns it (move or delete it and it stays that way). Use `blocks` for
  a block that belongs in every layout while the mod is installed.
