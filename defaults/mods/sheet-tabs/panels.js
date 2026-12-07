// Blocks mods add to the side panel (mod.json `blocks`, marked `added` in
// layout()): one with `tab` is part of that panel, one with `button` is a
// panel of its own. The same file is in sheet-tabs and tabs.

// The panel-body child showing, or null while the panel is closed.
export function openChild(panel, body) {
  return panel && !panel.hidden ? body?.active ?? null : null;
}

// The panel whose button is lit: an added block with `tab` lights that tab's.
export function shownPanel(panel, body) {
  const active = openChild(panel, body);
  return body?.children?.find(c => c.id === active)?.added?.tab ?? active;
}

// Added blocks with a button of their own: [{ id, label, icon }].
export function addedPanels(body) {
  return (body?.children ?? []).filter(c => c.added?.button && !c.hidden)
    .map(c => ({ id: c.id, label: c.added.button.label, icon: `mods/${c.added.mod}/${c.added.button.icon}` }));
}
