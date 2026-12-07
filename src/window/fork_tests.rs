// This fork's window tests, included into window.rs's `tests` module.

#[test]
fn link_handlers_run_on_every_layout_without_writing_it() {
    in_own_process("link_handlers_on_every_layout");
}

#[gpui::test]
fn link_handlers_on_every_layout(cx: &mut gpui::TestAppContext) {
    use serde_json::json;
    if !running_alone("link_handlers_on_every_layout") {
        return;
    }
    let layout = json!({ "id": "root", "type": "row", "children": [] });
    let (view, cx) = open_window(cx, "viewer", "", layout.clone());
    let home = crate::mods::app_dir();
    let path = home.join("layouts/test.json");
    for name in ["viewer", "other"] {
        let folder = home.join("mods").join(name);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("link.js"), r#"export function handleLink({ link, source }) {
            if (link.raw.endsWith("odd.md")) return "nope";
            return source.terminal === null && source.mod === "files" && link.path === link.raw ? "handled" : "pass";
        }"#).unwrap();
        std::fs::write(folder.join("mod.json"), r#"{"place":"none","link_handlers":[{"kind":"file","pattern":"\\.md$"}]}"#).unwrap();
    }
    let active = |this: &super::AppWindow| this.link_handlers.borrow().iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
    let main = std::fs::read_to_string(super::layout_path("main")).ok();

    // Installed handlers run on personal and shipped layouts, and neither file is written.
    view.update_in(cx, |this, window, cx| {
        this.sync_folders(window, cx);
        assert_eq!(active(this), ["other", "viewer"]);
        this.load_layout("main");
        this.refresh_link_handlers();
        assert_eq!(active(this), ["other", "viewer"]);
        this.load_layout("test");
        this.sync(window, cx);
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), layout.to_string());
    assert_eq!(std::fs::read_to_string(super::layout_path("main")).ok(), main);

    // The layout's own list orders them and turns one off.
    let mut listed = layout.clone();
    listed["link_handlers"] = json!(["viewer", "!other"]);
    std::fs::write(&path, listed.to_string()).unwrap();
    view.update_in(cx, |this, window, cx| {
        this.check_layout_file(window, cx);
        assert_eq!(active(this), ["viewer"]);
    });

    // A file offered by Files goes through them; one no rule matches comes back at once.
    let offer = |file: &std::path::Path, cx: &mut gpui::VisualTestContext| {
        if file.is_absolute() { std::fs::write(file, "x").unwrap(); }
        let (reply, answer) = async_channel::bounded(1);
        let (file, cwd) = (file.to_str().unwrap().to_owned(), home.to_str().map(str::to_owned));
        view.update_in(cx, |this, window, cx| this.offer_file("files".into(), file, None, cwd, reply, window, cx));
        cx.run_until_parked();
        answer.try_recv().unwrap()
    };
    assert_eq!(offer(&home.join("note.md"), cx), Ok(true));
    assert_eq!(offer(&home.join("note.txt"), cx), Ok(false));
    assert!(offer(std::path::Path::new("note.md"), cx).unwrap_err().contains("absolute path"));
    // An answer other than "handled" or "pass" fails the handler, which ends the offer.
    assert_eq!(offer(&home.join("odd.md"), cx), Ok(true));
    view.update(cx, |this, _| {
        assert!(this.link_errors["viewer"].contains(r#"handleLink returned "nope"; expected "handled" or "pass""#), "{:?}", this.link_errors);
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), listed.to_string());
}
