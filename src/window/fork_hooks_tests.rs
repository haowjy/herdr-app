// This fork's `callHandler` tests (fork_hooks.rs), included into window.rs's `tests` module.

#[test]
fn call_handler_finds_mods_checks_answers_and_turns_failures_into_toasts() {
    in_own_process("call_handler");
}

#[gpui::test]
fn call_handler(cx: &mut gpui::TestAppContext) {
    use crate::mods::{Answer, fork::{PASTE_HANDLER, ROW_HANDLER}};
    use serde_json::json;
    use std::time::Duration;
    if !running_alone("call_handler") {
        return;
    }
    let (view, cx) = open_window(cx, "unused", "export default () => null;", json!({ "id": "root", "type": "row", "children": [] }));
    // A mod with only paste.js and row.js: the window doesn't load it.
    let folder = crate::mods::mods_dir().join("handlers");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("paste.js"), r#"export async function handlePaste({ dir }) {
        if (dir === "throw") throw new Error("boom");
        if (dir === "hang") await __sleep(3600000);
        return dir;
    }"#).unwrap();
    std::fs::write(folder.join("row.js"), r#"export function handleRow({ args }) { return args.answer; }"#).unwrap();

    let toasts = |cx: &mut gpui::VisualTestContext| view.update(cx, |this, _| this.overlays.iter().filter(|o| o.kind == super::OverlayKind::Toast).count());
    let start = |handler, to: &str, payload: serde_json::Value, cx: &mut gpui::VisualTestContext| {
        let (reply, answer) = async_channel::bounded(1);
        view.update_in(cx, |this, window, cx| this.call_mod_handler(handler, to.into(), payload, reply, window, cx));
        cx.run_until_parked();
        answer
    };
    // What the call answered, and whether it showed a toast.
    let call = |handler, to: &str, payload, cx: &mut gpui::VisualTestContext| {
        let before = toasts(cx);
        let answer = start(handler, to, payload, cx).try_recv().unwrap();
        let shown = toasts(cx) > before;
        (match answer { Answer::Pass => json!(false), Answer::Handled(None) => json!(true), Answer::Handled(Some(path)) => json!(path) }, shown)
    };

    // A paste outlives exec's 30-second default; it fails only at 10 minutes.
    let answer = start(PASTE_HANDLER, "handlers", json!({ "dir": "hang" }), cx);
    cx.executor().advance_clock(Duration::from_secs(599));
    cx.run_until_parked();
    assert!(answer.try_recv().is_err());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(matches!(answer.try_recv().unwrap(), Answer::Handled(None)));
    assert!(toasts(cx) > 0);

    let paste = |dir: &str| json!({ "dir": dir });
    let row = |answer: &str| json!({ "args": { "answer": answer } });
    assert_eq!(call(PASTE_HANDLER, "handlers", paste("/tmp/made.png"), cx), (json!("/tmp/made.png"), false));
    assert_eq!(call(PASTE_HANDLER, "handlers", paste("pass"), cx), (json!(false), false));
    assert_eq!(call(ROW_HANDLER, "handlers", row("handled"), cx), (json!(true), false));
    assert_eq!(call(ROW_HANDLER, "handlers", row("pass"), cx), (json!(false), false));
    // Each failure stops there (handled) with a toast: a relative path, a path from a
    // row handler, a throw, a bad mod name, a mod without that module.
    for (handler, to, payload) in [
        (PASTE_HANDLER, "handlers", paste("made.png")),
        (ROW_HANDLER, "handlers", row("/tmp/made.png")),
        (PASTE_HANDLER, "handlers", paste("throw")),
        (PASTE_HANDLER, "", paste("/tmp")),
        (PASTE_HANDLER, ".hidden", paste("/tmp")),
        (PASTE_HANDLER, "../handlers", paste("/tmp")),
        (PASTE_HANDLER, "a\\b", paste("/tmp")),
        (PASTE_HANDLER, "unused", paste("/tmp")),
    ] {
        assert_eq!(call(handler, to, payload, cx), (json!(true), true), "{to}");
    }
}
