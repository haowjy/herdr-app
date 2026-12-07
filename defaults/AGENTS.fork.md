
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
