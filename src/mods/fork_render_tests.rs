// This fork's render tests, included into render_tests.rs.

#[gpui::test]
fn the_new_menu_lists_the_rows_mods_declare_after_its_own(cx: &mut TestAppContext) {
    cx.update(herdr_shell::init);
    let staged = Staged::new();
    let home = staged.0.join("login-home");
    std::fs::create_dir(&home).unwrap();
    let render = |cx: &mut TestAppContext| {
        let mut values = fixture(true, props(), updates("current", "current"));
        values.insert("appHome".into(), json!(staged.0.to_string_lossy()));
        let calls = Rc::new(RefCell::new(Calls::default()));
        let policy = Policy::new()
            .with_storage_path(staged.0.join("store-menus.json"))
            .with_capabilities(capabilities_at(home.clone(), staged.0.clone(), true))
            .with_host_module(module(values, calls.clone())).unwrap();
        let window = cx.add_window(|_, _| Empty);
        let mut session = window.update(cx, |_, window, cx| {
            DescriptionSession::load(ShellRuntime::new_isolated().unwrap(), staged.0.join("mods/new-menu"), policy, window, cx).unwrap()
        }).unwrap();
        cx.run_until_parked();
        let tree = window.update(cx, |_, window, cx| {
            let tree = session.describe(window, cx).unwrap();
            window.remove_window();
            tree
        }).unwrap();
        cx.run_until_parked();
        assert!(calls.borrow().unexpected.is_empty(), "{:?}", calls.borrow().unexpected);
        tree
    };
    let tree = render(cx);
    assert!(tree.contains("Open worktree") && !tree.contains("Probe"), "{tree}");
    let probe = staged.0.join("mods/probe");
    std::fs::create_dir_all(&probe).unwrap();
    std::fs::write(probe.join("main.js"), "export default () => null;").unwrap();
    std::fs::write(probe.join("mod.json"), r#"{"place":"none","menus":[
        {"menu":"new","title":"Probe new"},
        {"menu":"pane","title":"Probe another menu","command":"app.palette"},
        {"menu":"new","title":"Probe unknown command","command":"nothing.here"},
        {"menu":"new","title":"Probe missing argument","command":"mod.open"},
        {"menu":"new","title":"Probe missing mod","command":"mod.open","args":{"name":"gone"}},
        {"menu":"new","title":"Probe other mod's command","command":"menu.go"},
        {"menu":"global","title":"Probe unknown menu"},
        {"menu":"new","title":"   "},
        {"menu":"new","title":"Probe blank icon","icon":" "},
        {"menu":"new","title":"Probe overlay args not an object","args":"x"}
    ]}"#).unwrap();
    let tree = render(cx);
    let at = |label: &str| tree.rfind(label).unwrap_or_else(|| panic!("{label} missing: {tree}"));
    assert!(at("Open worktree") < at("Probe new"), "the mod's row follows Herdr's: {tree}");
    assert_eq!(tree.matches("Probe").count(), 1, "only its valid row shows: {tree}");
}
