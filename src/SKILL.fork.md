
## This build's additions

- Installed link handlers (`link.js` mods) run on every layout, for
  Ctrl/Cmd-clicked terminal links and for file clicks in the Files panel
  (`offerFile`). A layout's root `link_handlers` array orders them, and
  `"!name"` turns one off; nothing is written into the layout.
- A `menus` list in `mod.json` adds rows to the tab bar's + menu and to the
  Files panel's right-click menu; a row runs a command, opens the mod, or
  calls its `row.js` (`"handler": true`).
- `"paste_handler": true` in `mod.json` gives a mod's `paste.js` the paste key
  in the Files panel, with the folder the header names.
- A `blocks` list in `mod.json` adds the mod's blocks to every layout that has
  the target node, shipped ones included; they are never written into a layout
  file, and their ids become `<mod>:<id>`.
- Mods' `fs/promises` has `stat` and ranged `readFile` (`{ position, length }`).
