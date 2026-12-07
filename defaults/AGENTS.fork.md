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
