/** The mark `layout()` puts on a block a mod's mod.json `blocks` added (its `added` field).
 *  `tab`: the panel it is part of. `button`: its own tab-bar button (`icon` is a path in
 *  the mod's folder). layout.set leaves marked blocks out of the layout file. */
export type AddedBlock = { mod: string; tab?: string; button?: { label: string; icon: string } };
