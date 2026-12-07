#[gpui::test]
fn tab_bars_light_a_panel_for_its_added_blocks_and_show_added_buttons(cx: &mut TestAppContext) {
    cx.update(herdr_shell::init);
    let staged = Staged::new();
    for entry in ["mods/sheet-tabs", "mods/tabs"] {
        let files_button = |active: &str, cx: &mut TestAppContext| {
            let mut values = fixture(true, props(), updates("current", "current"));
            values.insert("checking".into(), json!(true));
            let layout = values.get_mut("layout").unwrap();
            let panel = &mut layout["children"][1]["children"][1]["children"][1]["children"][1];
            panel["hidden"] = json!(false);
            let body = &mut panel["children"][0];
            assert_eq!(body["id"], "panel-body");
            body["active"] = json!(active);
            let children = body["children"].as_array_mut().unwrap();
            children.push(json!({"id":"viewer:doc","type":"block","content":{"mod":"viewer"},"added":{"mod":"viewer","tab":"files"}}));
            children.push(json!({"id":"viewer:brief","type":"block","content":{"mod":"viewer"},"added":{"mod":"viewer","button":{"label":"Brief","icon":"brief.svg"}}}));
            let tree = describe_with_values(cx, &staged, entry, values, Some("this.rowWidth = 2000;")).unwrap();
            assert!(tree.contains("mods/viewer/brief.svg") && tree.contains("panel-viewer:brief"), "{entry}: {tree}");
            tree.lines().find(|line| line.contains("panel-files")).unwrap().to_owned()
        };
        let lit = files_button("files", cx);
        assert_eq!(files_button("viewer:doc", cx), lit, "{entry}");
        assert_ne!(files_button("changes", cx), lit, "{entry}");
    }
}
