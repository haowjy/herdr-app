
// This build's additions (fork).

/** Offers a file to the layout's link handlers as if its path were Ctrl/Cmd-clicked in a
 *  terminal on machine `on` (null or omitted: this one, or its WSL guest). `path` must be
 *  absolute there. Handlers get `source.terminal` null, `source.mod` this mod's name, `machine`
 *  and `cwd` from the options, and the focused pane, tab and space.
 *  Resolves true when a handler took it or failed (Herdr shows the error as for terminal links),
 *  false when the caller should open it itself. Rejects when the path isn't absolute. */
export function offerFile(path: string, options?: { on?: string | null; cwd?: string | null }): Promise<boolean>;

/** The mark `layout()` puts on a block a mod's mod.json `blocks` added (its `added` field).
 *  `tab`: the panel it is part of. `button`: its own tab-bar button (`icon` is a path in
 *  the mod's folder). layout.set leaves marked blocks out of the layout file. */
export type AddedBlock = { mod: string; tab?: string; button?: { label: string; icon: string } };

/** Calls mod `mod`'s handler whether or not it is on screen: `"paste"` runs its paste.js
 *  `handlePaste(payload)`, `"row"` its row.js `handleRow(payload)`. Resolves false when it
 *  answered "pass", true for "handled", and for paste the absolute path it answered with (the
 *  file it made). A handler that fails or doesn't answer in time (paste: 10 minutes, row: 30
 *  seconds) shows a toast and resolves true. Rejects for an unknown handler name. Files and
 *  the menus call it for you. */
export function callHandler(mod: string, handler: "paste" | "row", payload: unknown): Promise<boolean | string>;
