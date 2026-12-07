// Blocks mods add to the side panel (mod.json `blocks`, marked `added` in
// layout()): one with `tab` is part of that panel, one with `button` is a
// panel of its own. The same file is in sheet-tabs and tabs.

// The panel-body child Herdr shows, picked as Rust's active_child picks it:
// the visible active one, else the first visible one (active can name a block
// whose mod is gone).
function shownChild(body) {
  const visible = (body?.children ?? []).filter(c => !c.hidden);
  return visible.find(c => c.id === body?.active) ?? visible[0] ?? null;
}

// The panel-body child showing, or null while the panel is closed.
export function openChild(panel, body) {
  return panel && !panel.hidden ? shownChild(body)?.id ?? null : null;
}

// The panel whose button is lit: an added block with `tab` lights that tab's.
export function shownPanel(panel, body) {
  const child = panel && !panel.hidden ? shownChild(body) : null;
  return child?.added?.tab ?? child?.id ?? null;
}

// The tab whose added block panel-body shows, open or closed: a space switch
// that closes the panel selects that tab, so reopening shows its own list.
export function addedTab(body) {
  return shownChild(body)?.added?.tab ?? null;
}

// Added blocks with a button of their own: [{ id, label, icon }].
export function addedPanels(body) {
  return (body?.children ?? []).filter(c => c.added?.button && !c.hidden)
    .map(c => ({ id: c.id, label: c.added.button.label, icon: `mods/${c.added.mod}/${c.added.button.icon}` }));
}
