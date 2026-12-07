#[test]
fn mod_blocks_show_in_layouts_without_being_written() {
    in_own_process("mod_blocks");
}

#[gpui::test]
fn mod_blocks(cx: &mut gpui::TestAppContext) {
    use serde_json::json;
    if !running_alone("mod_blocks") { return; }
    let layout = json!({"id":"test","type":"row","children":[
        {"id":"lists","type":"column","children":[{"id":"a","type":"block","content":{"mod":"viewer"}}]},
        {"id":"panel-body","type":"stack","active":"files","children":[
            {"id":"files","type":"block","content":{"mod":"viewer"}},
            {"id":"changes","type":"block","content":{"mod":"viewer"}}]}]});
    let (view, cx) = open_window(cx, "viewer", "export default () => null;", layout);
    let path = super::layout_path("test");
    let written = std::fs::read_to_string(&path).unwrap();
    let manifest = crate::mods::mods_dir().join("viewer/mod.json");
    std::fs::write(&manifest, json!({"place":"none","blocks":[
        {"in":"panel-body","after":"files","tab":"files","block":{"id":"doc","type":"block","content":{"mod":"viewer"}}},
        {"in":"gone","block":{"id":"lost","type":"block","content":{"mod":"viewer"}}}]}).to_string()).unwrap();
    view.update_in(cx, |this, window, cx| {
        this.sync_folders(window, cx);
        assert!(this.chrome.find("viewer:doc").is_some());
        let errors = this.control(json!({"status": true}), window, cx)["errors"].to_string();
        assert!(errors.contains("viewer:lost"), "{errors}");
        this.run("layout.select", json!({"stack":"panel-body","child":"viewer:doc"}), window, cx);
        this.save();
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), written);
    let state = super::read_state("test");
    assert_eq!(state.nodes["panel-body"].active.as_deref(), Some("viewer:doc"));
    assert!(!state.file.unwrap().to_string().contains("viewer:"));

    // A restart finds the click; a mod's layout.set of what layout() showed leaves the block out of the file.
    view.update_in(cx, |this, window, cx| {
        this.load_layout("test");
        this.sync(window, cx);
        assert_eq!(this.chrome.find("panel-body").unwrap().active_child().unwrap().id, "viewer:doc");
        let mut tree = serde_json::to_value(&this.chrome).unwrap();
        tree["children"][0]["size"] = json!({"px": 200});
        this.run("layout.set", json!({"layout": tree}), window, cx);
        assert!(this.chrome.find("viewer:doc").is_some());
    });
    let file = std::fs::read_to_string(&path).unwrap();
    // layout.set writes clicks into a personal file, so `active` may name the block; the block stays out.
    assert!(file.contains("200") && !file.contains(r#""id": "viewer:"#) && !file.contains("added"), "{file}");

    // Herdr's own layout gets them too; removing them gives every layout back.
    view.update_in(cx, |this, window, cx| {
        this.load_layout("main");
        assert!(this.chrome.find("viewer:doc").is_some());
        this.load_layout("test");
        std::fs::write(&manifest, r#"{"place":"none"}"#).unwrap();
        this.sync_folders(window, cx);
        assert!(this.chrome.find("viewer:doc").is_none());
        assert!(this.block_problems.is_empty());
        this.save();
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), file);
}
