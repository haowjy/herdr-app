
## This build's additions

- Installed link handlers (`link.js` mods) run on every layout, for
  Ctrl/Cmd-clicked terminal links and for file clicks in the Files panel
  (`offerFile`). A layout's root `link_handlers` array orders them, and
  `"!name"` turns one off; nothing is written into the layout.
- A `menus` list in `mod.json` adds rows to the tab bar's + menu.
