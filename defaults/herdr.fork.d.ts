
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
