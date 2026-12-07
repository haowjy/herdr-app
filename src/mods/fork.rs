//! This fork's additions to the `herdr` module mods import. They live here,
//! not in mods.rs, so the fork's diff in that file stays a call site.

use super::*;

pub(super) fn functions(module: HostModule, inst: &Instance) -> HostModule {
    module.async_function("offerFile", {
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
