//! Mods' blocks in the shown layout (layout/blocks.rs has the tree side).

use super::AppWindow;
use crate::layout::Node;
use crate::mods::Found;
use std::collections::BTreeMap;

impl AppWindow {
    /// The tree shown for a layout file's tree: the file plus the installed
    /// mods' blocks (layout/blocks.rs). Every `file_chrome` comes from here.
    pub(super) fn with_blocks(&mut self, file: &Node) -> Node {
        let (shown, problems) = file.with_blocks(self.folders.values().flat_map(|f| f.blocks.iter()));
        self.block_problems = problems;
        shown
    }

    pub(super) fn reapply_blocks(&mut self) {
        let blocks = self.folders.values().flat_map(|f| f.blocks.iter());
        let (file, chrome, problems) = crate::layout::reapply_blocks(&self.file_chrome, &self.chrome, self.picked_theme.clone(), blocks);
        (self.file_chrome, self.block_problems) = (file, problems);
        *self.chrome_mut() = chrome;
    }

    /// Whether a rescan changed any mod's blocks.
    pub(super) fn blocks_differ(&self, found: &BTreeMap<String, Found>) -> bool {
        !self.folders.values().flat_map(|f| f.blocks.iter()).eq(found.values().flat_map(|f| f.blocks.iter()))
    }
}
