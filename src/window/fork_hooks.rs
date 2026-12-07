//! This fork's window hooks: link handlers for files a mod offers
//! (`offerFile`), the handler run that terminal links share, and
//! `callHandler` (paste and menu-row handlers). They live
//! here, not in window.rs, so the fork's diff there stays call sites.

use super::*;

impl AppWindow {
    /// `offerFile` from mod `from`: the link handlers get the file as if it
    /// were Ctrl/Cmd-clicked in the focused pane; `reply` gets whether it was
    /// taken (or a handler failed), or why the offer itself was wrong.
    pub(super) fn offer_file(&mut self, from: String, path: String, on: Option<String>, cwd: Option<String>, reply: async_channel::Sender<Result<bool, String>>, window: &mut Window, cx: &mut Context<Self>) {
        let remote = on.is_some();
        // Taken at click time: focus can move while the path resolves.
        let source = json!({
            "terminal": null,
            "mod": from,
            "machine": on,
            "cwd": cwd,
            "pane": self.model.focused_pane(),
            "tab": self.model.active_tab().map(|t| &t.id),
            "space": self.model.active_space().map(|s| &s.id),
        });
        cx.spawn_in(window, async move |this, cx| {
            let resolved = cx.background_executor().spawn(async move { crate::links::resolve_offered(&path, remote) }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                let resolved = match resolved {
                    Ok(resolved) => resolved,
                    Err(error) => { let _ = reply.try_send(Err(error)); return; }
                };
                let handlers = resolved.click(&this.link_handlers.borrow()).map(|click| click.handlers).unwrap_or_default();
                if handlers.is_empty() {
                    let _ = reply.try_send(Ok(false));
                    return;
                }
                this.offer_link(handlers, source, move |taken| { let _ = reply.try_send(Ok(taken)); }, window, cx);
            });
        }).detach();
    }

    /// Offers a link to its handlers in order; `done` gets whether one took it.
    /// A failing handler counts as taken: it stops the offer, shows a toast and
    /// stays in `herdr-app status`.
    pub(super) fn offer_link(&mut self, handlers: Vec<(String, Value)>, source: Value, done: impl FnOnce(bool) + 'static, window: &mut Window, cx: &mut Context<Self>) {
        let handlers: Vec<_> = handlers.into_iter().map(|(id, link)| {
            let dir = self.folders.get(&id).map(|f| f.dir.clone());
            (id, (dir, link))
        }).collect();
        let id = mods::new_overlay_id();
        let task_id = id.clone();
        let task = cx.spawn_in(window, async move |this, cx| {
            let result = crate::links::dispatch(handlers, |name, (dir, link)| {
                let call = this.update_in(cx, |this, window, cx| {
                    this.link_errors.remove(name);
                    let dir = dir.ok_or_else(|| anyhow::anyhow!("no mod folder {name:?}"))?;
                    let payload = json!({ "link": link, "source": source });
                    Ok::<_, anyhow::Error>(mods::call_handler(mods::LINK_HANDLER, name, &dir, &payload, window, cx))
                });
                async move {
                    let call = call.map_err(|e| e.to_string())?.map_err(|e| format!("{e:#}"))?;
                    call.await.map(|answer| answer.handled()).map_err(|e| format!("{e:#}"))
                }
            }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(task) = this.link_tasks.remove(&task_id) {
                    task.detach();
                }
                match result {
                    Ok(handled) => done(handled),
                    Err((name, error)) => {
                        tracing::warn!(mod_name = %name, "link.js: {error}");
                        this.error_notice(&format!("Link handler {name} failed"), &error, window, cx);
                        this.link_errors.insert(name, error);
                        done(true);
                    }
                }
            });
        });
        self.link_tasks.insert(id, task);
    }

    /// `callHandler`: runs mod `to`'s `handler` with `payload`. A failure shows
    /// a toast like a failed link handler and answers handled: it stops there.
    pub(super) fn call_mod_handler(&mut self, handler: mods::Handler, to: String, payload: Value, reply: async_channel::Sender<mods::Answer>, window: &mut Window, cx: &mut Context<Self>) {
        // From mods/ itself, as the menus and Files find handlers: a mod with
        // only paste.js or row.js isn't among the mods the window loads.
        let dir = mods::mods_dir().join(&to);
        let call = if to.is_empty() || to.starts_with('.') || to.contains(['/', '\\']) {
            Err(anyhow::anyhow!("no mod named {to:?}"))
        } else if !dir.join(handler.module).is_file() {
            Err(anyhow::anyhow!("mods/{to} has no {}", handler.module))
        } else {
            Ok(mods::call_handler(handler, &to, &dir, &payload, window, cx))
        };
        cx.spawn_in(window, async move |this, cx| {
            let answer = match call {
                Ok(call) => call.await,
                Err(error) => Err(error),
            };
            let answer = answer.unwrap_or_else(|error| {
                let error = format!("{error:#}");
                tracing::warn!(mod_name = %to, "{}: {error}", handler.module);
                let _ = this.update_in(cx, |this, window, cx| {
                    this.error_notice(&format!("{} in {to} failed", handler.export), &error, window, cx);
                });
                mods::Answer::Handled(None)
            });
            let _ = reply.try_send(answer);
        }).detach();
    }
}
