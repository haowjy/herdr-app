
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

### Rows in the + menu: `menus` in `mod.json`

`"menus"` in `mod.json` adds rows to the tab bar's + menu each time it
opens, after Herdr's own rows and below a line. Each row has `"menu": "new"`
and a `title`; `icon` is an optional SVG path such as
`"mods/<name>/icon.svg"`. A row with a `command` runs it with `args`, checked
like a palette entry. A row without one opens this mod as an overlay, sized
by its `mod.json` `"overlay"` (a dialog unless that says otherwise), with
`props()` = `{menu, target, args, overlay}`: `args` is the row's optional
`args` object (`{}` if absent), so a mod with several rows can tell which
one was picked, and `target` is `{space, folder}` (the active space and the
focused pane's folder). For example:

```json
{
  "place": "none",
  "overlay": { "kind": "dialog", "width": 460, "height": 280 },
  "menus": [
    { "menu": "new", "title": "New checkout…", "icon": "mods/my-checkout/icon.svg" },
    { "menu": "new", "title": "Open the palette", "command": "app.palette" }
  ]
}
```

Malformed rows are skipped without a warning: an unknown `menu`, a missing
or blank `title`, a blank `icon`, `args` that isn't an object, a command that
isn't an app command with its required arguments or this mod's own
`<mod>.<command>`, `mod.open` of a mod that isn't there, or a row without a
command in a mod without `main.js`. If a row doesn't show, check it against
these. A mod can't remove or reorder Herdr's rows.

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
