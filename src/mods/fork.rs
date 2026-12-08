//! This fork's additions to the `herdr` module mods import. They live here,
//! not in mods.rs, so the fork's diff in that file stays a call site.

use super::*;

/// `paste.js` in a mod whose mod.json says `"paste_handler": true`: the Files
/// panel's paste key, with `{dir, on}`. As long as `exec` may run: saving a
/// large or remote paste takes minutes.
pub(crate) const PASTE_HANDLER: Handler = Handler { module: "paste.js", export: "handlePaste", answers_path: true, timeout: EXEC_MAX };
/// `row.js` in a mod whose `menus` row says `"handler": true`: the row was picked.
pub(crate) const ROW_HANDLER: Handler = Handler { module: "row.js", export: "handleRow", answers_path: false, timeout: Duration::from_secs(30) };

pub(super) fn functions(module: HostModule, inst: &Instance) -> HostModule {
    module.async_function("callHandler", |a| {
        let to = a.string(0)?.to_owned();
        let handler = match a.string(1)? {
            "paste" => PASTE_HANDLER,
            "row" => ROW_HANDLER,
            other => return Err(HostError::new(format!("unknown handler {other:?}; expected \"paste\" or \"row\""))),
        };
        let payload = from_host(a.value(2)?);
        let (reply, answer) = async_channel::bounded(1);
        request(Request::CallHandler { handler, to, payload, reply });
        Ok(async move {
            match answer.recv().await.map_err(|_| HostError::new("no window to call the handler in"))? {
                Answer::Pass => Ok(HostValue::Bool(false)),
                Answer::Handled(None) => Ok(HostValue::Bool(true)),
                Answer::Handled(Some(path)) => Ok(HostValue::Str(path)),
            }
        })
    })
    .async_function("offerFile", {
        let from = inst.name.clone();
        move |a| {
            let path = a.string(0)?.to_owned();
            let (reply, answer) = async_channel::bounded(1);
            request(Request::OfferFile { from: from.clone(), path, on: opt_str(a.get(1), "on"), cwd: opt_str(a.get(1), "cwd"), reply });
            Ok(async move {
                let handled = answer.recv().await.map_err(|_| HostError::new("no window to offer the file to"))?;
                handled.map(HostValue::Bool).map_err(HostError::new)
            })
        }
    })
}
