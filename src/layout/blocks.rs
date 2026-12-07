//! Blocks mods add to layouts (`mod.json` `blocks`). They join the tree Herdr
//! shows, never a layout file: `with_blocks` adds them to whatever a file
//! holds, `without_blocks` takes them out again before anything is written.

use super::{Content, Kind, Node, ThemeChoice};
use crate::layout_sync::{State, without_clicks};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::rc::Rc;

/// The mark on an added block: which mod added it and how a tab bar treats it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Added {
    #[serde(rename = "mod")]
    pub by: String,
    /// Part of this panel: its tab-bar button stays lit while the block shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
    /// A tab-bar button of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<TabButton>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TabButton {
    pub label: String,
    /// An SVG in the mod's folder.
    pub icon: String,
}

/// Where among the target's children a block goes.
#[derive(Clone, Debug, PartialEq)]
pub enum At {
    End,
    Before(String),
    After(String),
}

/// One `blocks` entry of a mod, ready to add: its node carries the
/// namespaced id (`<mod>:<id>`) and the `added` mark.
#[derive(Clone, Debug, PartialEq)]
pub struct ModBlock {
    pub node: Node,
    pub target: String,
    pub at: At,
}

#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "in")]
    target: String,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    after: Option<String>,
    #[serde(default)]
    tab: Option<String>,
    #[serde(default)]
    button: Option<TabButton>,
    block: Node,
}

impl ModBlock {
    /// Mod `name`'s blocks from its mod.json text (none without a `blocks`
    /// key). A broken list is added to `error` and keeps the `previous` blocks;
    /// so does a mod.json that can't be read or parsed while the mod has blocks.
    pub fn from_manifest(name: &str, source: &std::io::Result<String>, previous: Option<&Rc<[ModBlock]>>, error: &mut Option<String>) -> Rc<[ModBlock]> {
        let previous = previous.filter(|p| !p.is_empty());
        // The same unreadable mod.json may already be reported for link_handlers.
        let unreadable = |e: String, error: &mut Option<String>| match previous {
            Some(p) => {
                error.get_or_insert(e);
                p.clone()
            }
            None => Rc::from([]),
        };
        let manifest: Value = match source {
            Ok(s) => match serde_json::from_str(s) {
                Ok(m) => m,
                Err(e) => return unreadable(format!("mod.json: {e}"), error),
            },
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return unreadable(format!("mod.json: {e}"), error),
            Err(_) => return Rc::from([]),
        };
        if !manifest.is_object() {
            return unreadable("mod.json: expected a top-level object".into(), error);
        }
        let Some(blocks) = manifest.get("blocks") else { return Rc::from([]) };
        Self::read(name, blocks).map(Into::into).unwrap_or_else(|e| {
            let e = format!("mod.json blocks: {e}");
            *error = Some(error.take().map_or(e.clone(), |other| format!("{other}; {e}")));
            previous.cloned().unwrap_or_else(|| Rc::from([]))
        })
    }

    /// Reads mod `name`'s `blocks` list from its mod.json.
    pub fn read(name: &str, blocks: &Value) -> Result<Vec<ModBlock>, String> {
        let entries: Vec<Entry> = serde_json::from_value(blocks.clone()).map_err(|e| e.to_string())?;
        let mut out: Vec<ModBlock> = Vec::new();
        for (i, e) in entries.into_iter().enumerate() {
            let at = |problem: &str| format!("block {i}: {problem}");
            let mut node = e.block;
            if node.id.is_empty() {
                return Err(at("needs an id"));
            }
            if !matches!(node.kind, Kind::Block { content: Content::Mod { .. } }) {
                return Err(at("must be a block showing a mod"));
            }
            if node.options.is_some() || !node.floating.is_empty() {
                return Err(at("can't have options or floating blocks"));
            }
            if e.before.is_some() && e.after.is_some() {
                return Err(at("before and after can't both be set"));
            }
            if e.tab.is_some() && e.button.is_some() {
                return Err(at("tab and button can't both be set"));
            }
            node.id = format!("{name}:{}", node.id);
            if out.iter().any(|b| b.node.id == node.id) {
                return Err(at(&format!("id {:?} is used twice", node.id)));
            }
            node.added = Some(Added { by: name.to_owned(), tab: e.tab, button: e.button });
            let at = match (e.before, e.after) {
                (Some(s), _) => At::Before(s),
                (_, Some(s)) => At::After(s),
                _ => At::End,
            };
            out.push(ModBlock { node, target: e.target, at });
        }
        Ok(out)
    }
}

impl Node {
    /// The tree Herdr shows for a layout file: the file's own nodes (blocks
    /// added earlier dropped) plus `blocks`, each where its target is. Also
    /// returns why any block isn't where it asked to be.
    pub fn with_blocks<'a>(&self, blocks: impl IntoIterator<Item = &'a ModBlock>) -> (Node, Vec<String>) {
        let mut out = self.without_blocks();
        let mut problems = Vec::new();
        for b in blocks {
            let id = &b.node.id;
            if out.find(id).is_some() {
                problems.push(format!("block {id:?} not added: the layout already has a node {id:?}"));
                continue;
            }
            let Some(target) = out.find_mut(&b.target) else {
                problems.push(format!("block {id:?} not added: no node {:?}", b.target));
                continue;
            };
            let Some(children) = target.children_mut() else {
                problems.push(format!("block {id:?} not added: {:?} is a block, not a row, column or stack", b.target));
                continue;
            };
            let i = match &b.at {
                At::End => None,
                At::Before(s) => children.iter().position(|c| c.id == *s),
                // After the sibling and the blocks already added after it, so
                // several keep the order they were declared in.
                At::After(s) => children.iter().position(|c| c.id == *s).map(|i| {
                    i + 1 + children[i + 1..].iter().take_while(|c| c.added.is_some()).count()
                }),
            };
            if i.is_none() && let At::Before(s) | At::After(s) = &b.at {
                problems.push(format!("block {id:?} added at the end of {:?}: no node {s:?} in it", b.target));
            }
            children.insert(i.unwrap_or(children.len()), b.node.clone());
        }
        (out, problems)
    }

    /// The tree without the blocks mods added: what a layout file holds.
    /// Nothing else moves (a stack's `active` naming one stays a click).
    pub fn without_blocks(&self) -> Node {
        let mut out = self.clone();
        strip(&mut out);
        out
    }
}

/// The mods' blocks changed: the file's tree and the shown one (`chrome`: the
/// file, its clicks and unsaved edits) take the new set. Clicks are kept; a
/// removed block's are skipped, as for any node that's gone.
pub fn reapply_blocks<'a>(
    file: &Node,
    chrome: &Node,
    picked_theme: Option<ThemeChoice>,
    blocks: impl IntoIterator<Item = &'a ModBlock> + Clone,
) -> (Node, Node, Vec<String>) {
    let mut clicks = State::between(file, chrome);
    clicks.theme = picked_theme;
    let (file, _) = file.with_blocks(blocks.clone());
    let (mut shown, problems) = without_clicks(&file, chrome).with_blocks(blocks);
    clicks.apply(&mut shown);
    (file, shown, problems)
}

fn strip(n: &mut Node) {
    if let Some(children) = n.children_mut() {
        children.retain(|c| c.added.is_none());
        children.iter_mut().for_each(strip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn main_like() -> Node {
        serde_json::from_value(json!({ "id": "root", "type": "row", "children": [
            { "id": "lists", "type": "column", "children": [
                { "id": "spaces", "type": "block", "size": { "weight": 1 }, "content": { "mod": "spaces" } },
                { "id": "agents", "type": "block", "size": { "weight": 1 }, "content": { "mod": "agents" } } ] },
            { "id": "panel-body", "type": "stack", "active": "files", "children": [
                { "id": "files", "type": "block", "content": { "mod": "files" } },
                { "id": "changes", "type": "block", "content": { "mod": "changes" } } ] } ] }))
        .unwrap()
    }

    fn ids(n: &Node, id: &str) -> Vec<String> {
        n.find(id).unwrap().children().iter().map(|c| c.id.clone()).collect()
    }

    fn viewer() -> Vec<ModBlock> {
        ModBlock::read("viewer", &json!([
            { "in": "panel-body", "after": "files", "tab": "files",
              "block": { "id": "files-doc", "type": "block", "content": { "mod": "viewer", "props": { "panel": true } } } },
            { "in": "lists", "after": "agents",
              "block": { "id": "notes", "type": "block", "min": 32, "size": { "weight": 1 }, "content": { "mod": "viewer" } } },
            { "in": "panel-body", "button": { "label": "Brief", "icon": "brief.svg" },
              "block": { "id": "brief", "type": "block", "content": { "mod": "viewer" } } }
        ]))
        .unwrap()
    }

    #[test]
    fn blocks_join_their_targets_and_leave_the_file_as_it_was() {
        let file = main_like();
        let (shown, problems) = file.with_blocks(&viewer());
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(ids(&shown, "panel-body"), ["files", "viewer:files-doc", "changes", "viewer:brief"]);
        assert_eq!(ids(&shown, "lists"), ["spaces", "agents", "viewer:notes"]);
        let doc = shown.find("viewer:files-doc").unwrap();
        assert_eq!(doc.added, Some(Added { by: "viewer".into(), tab: Some("files".into()), button: None }));
        assert_eq!(shown.find("viewer:brief").unwrap().added.as_ref().unwrap().button.as_ref().unwrap().label, "Brief");
        // layout() shows the mark; the file never gets it.
        let published = serde_json::to_value(&shown).unwrap();
        assert_eq!(published["children"][1]["children"][1]["added"], json!({ "mod": "viewer", "tab": "files" }));
        assert_eq!(shown.without_blocks(), file);
        // A tree that went through a mod (layout() then layout.set) loses them the same way.
        let round: Node = serde_json::from_value(published).unwrap();
        assert_eq!(round.without_blocks(), file);
        // Adding again replaces rather than doubles.
        assert_eq!(shown.with_blocks(&viewer()).0, shown);
        assert_eq!(shown.with_blocks(&[]).0, file);
    }

    #[test]
    fn after_keeps_declared_order_and_stripping_keeps_clicks_and_sizes() {
        let blocks = ModBlock::read("m", &json!([
            { "in": "panel-body", "after": "files", "block": { "id": "a", "type": "block", "content": { "mod": "m" } } },
            { "in": "panel-body", "after": "files", "block": { "id": "b", "type": "block", "content": { "mod": "m" } } },
            { "in": "panel-body", "before": "changes", "block": { "id": "c", "type": "block", "content": { "mod": "m" } } }
        ]))
        .unwrap();
        let (mut shown, _) = main_like().with_blocks(&blocks);
        assert_eq!(ids(&shown, "panel-body"), ["files", "m:a", "m:b", "m:c", "changes"]);
        assert!(shown.select("panel-body", "m:b"));
        let stripped = shown.without_blocks();
        assert_eq!(ids(&stripped, "panel-body"), ["files", "changes"]);
        let Kind::Stack { active, .. } = &stripped.find("panel-body").unwrap().kind else { panic!() };
        assert_eq!(active.as_deref(), Some("m:b"));
        assert_eq!(stripped.find("spaces").unwrap().size, main_like().find("spaces").unwrap().size);
    }

    #[test]
    fn reapplying_keeps_clicks_and_drops_a_removed_mods_blocks() {
        let blocks = viewer();
        let (file, _) = main_like().with_blocks(&blocks);
        let mut chrome = file.clone();
        assert!(chrome.select("panel-body", "viewer:files-doc"));
        chrome.find_mut("viewer:notes").unwrap().size = Some(super::super::Size::Px { px: 120.0 });
        // A mod edit that keeps the blocks changes nothing shown.
        let (again, shown, problems) = reapply_blocks(&file, &chrome, None, &blocks);
        assert_eq!((again, &shown, problems.len()), (file.clone(), &chrome, 0));
        // The mod goes: its blocks and their clicks go; the file's own clicks stay.
        chrome.find_mut("spaces").unwrap().size = Some(super::super::Size::Px { px: 90.0 });
        let (gone, shown, _) = reapply_blocks(&file, &chrome, None, &[]);
        assert_eq!(gone, main_like());
        assert_eq!(ids(&shown, "panel-body"), ["files", "changes"]);
        assert_eq!(shown.find("panel-body").unwrap().active_child().unwrap().id, "files");
        assert_eq!(shown.find("spaces").unwrap().size, Some(super::super::Size::Px { px: 90.0 }));
    }

    #[test]
    fn a_missing_target_or_sibling_is_reported() {
        let blocks = ModBlock::read("m", &json!([
            { "in": "gone", "block": { "id": "a", "type": "block", "content": { "mod": "m" } } },
            { "in": "files", "block": { "id": "b", "type": "block", "content": { "mod": "m" } } },
            { "in": "panel-body", "after": "gone", "block": { "id": "c", "type": "block", "content": { "mod": "m" } } }
        ]))
        .unwrap();
        let (shown, problems) = main_like().with_blocks(&blocks);
        assert_eq!(problems, [
            r#"block "m:a" not added: no node "gone""#,
            r#"block "m:b" not added: "files" is a block, not a row, column or stack"#,
            r#"block "m:c" added at the end of "panel-body": no node "gone" in it"#,
        ]);
        assert_eq!(ids(&shown, "panel-body"), ["files", "changes", "m:c"]);
        // A file that already has the id keeps its own node.
        let mut taken = main_like();
        taken.find_mut("files").unwrap().id = "m:c".into();
        let (shown, problems) = taken.with_blocks(&blocks[2..]);
        assert_eq!(ids(&shown, "panel-body"), ["m:c", "changes"]);
        assert!(problems[0].contains("already has a node"), "{problems:?}");
    }

    #[test]
    fn a_broken_manifest_keeps_the_blocks_a_mod_had() {
        let mut error = Some("link".to_owned());
        let good = Ok(json!({ "blocks": [{ "in": "x", "block": { "id": "a", "type": "block", "content": { "mod": "m" } } }] }).to_string());
        let had = ModBlock::from_manifest("m", &good, None, &mut error);
        assert_eq!((had.len(), error.as_deref()), (1, Some("link")));
        let broken = Ok(r#"{ "blocks": [{ "in": "x" }] }"#.to_owned());
        let kept = ModBlock::from_manifest("m", &broken, Some(&had), &mut error);
        assert!(Rc::ptr_eq(&kept, &had));
        assert!(error.unwrap().starts_with("link; mod.json blocks: "));
        assert!(ModBlock::from_manifest("m", &Ok("{}".into()), Some(&had), &mut None).is_empty());
    }

    #[test]
    fn an_unparsable_manifest_keeps_the_blocks_and_reports_once() {
        let good = Ok(json!({ "blocks": [{ "in": "x", "block": { "id": "a", "type": "block", "content": { "mod": "m" } } }] }).to_string());
        let had = ModBlock::from_manifest("m", &good, None, &mut None);
        let half_written = Ok(r#"{ "blocks": [ "#.to_owned());
        let mut error = None;
        assert!(Rc::ptr_eq(&ModBlock::from_manifest("m", &half_written, Some(&had), &mut error), &had));
        assert!(error.unwrap().starts_with("mod.json: "));
        let mut error = Some("mod.json: from link_handlers".to_owned());
        ModBlock::from_manifest("m", &Ok("[]".into()), Some(&had), &mut error);
        assert_eq!(error.as_deref(), Some("mod.json: from link_handlers"));
        let mut error = None;
        assert!(ModBlock::from_manifest("m", &half_written, None, &mut error).is_empty());
        assert_eq!(error, None);
    }

    #[test]
    fn malformed_entries_reject_the_list() {
        let block = json!({ "id": "a", "type": "block", "content": { "mod": "m" } });
        for (entry, error) in [
            (json!({ "block": block }), "missing field `in`"),
            (json!({ "in": "x", "block": { "type": "block", "content": { "mod": "m" } } }), "needs an id"),
            (json!({ "in": "x", "block": { "id": "a", "type": "row", "children": [] } }), "showing a mod"),
            (json!({ "in": "x", "block": { "id": "a", "type": "block", "content": { "tab": "active" } } }), "showing a mod"),
            (json!({ "in": "x", "before": "y", "after": "z", "block": block }), "both"),
            (json!({ "in": "x", "tab": "files", "button": { "label": "A", "icon": "a.svg" }, "block": block }), "both"),
            (json!({ "in": "x", "button": { "label": "A" }, "block": block }), "icon"),
        ] {
            let e = ModBlock::read("m", &json!([entry])).unwrap_err();
            assert!(e.contains(error), "{e}");
        }
        let twice = ModBlock::read("m", &json!([{ "in": "x", "block": block }, { "in": "y", "block": block }]));
        assert!(twice.unwrap_err().contains("used twice"));
    }
}
