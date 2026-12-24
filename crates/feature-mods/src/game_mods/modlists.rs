//! The installed Wabbajack modlists on the game's Mods tab.

use std::path::PathBuf;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};
use irori_services_mods::ModsServiceExt as _;
use irori_ui::backend;
use irori_ui::i18n::{t, t_args};
use irori_ui::surface::surface_inset;

use super::helpers::{notify_success, run_reporting};
use super::{ModsPanel, btn_ghost, btn_outline, muted_xs, spawn_update};

impl ModsPanel {
    pub(super) fn load_modlists(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (b, id) = (backend(cx), self.id.clone());
        let task = irori_ui::run(cx, async move { b.wabbajack_installed(&id).await });
        spawn_update(task, window, cx, |this, found, _| match found {
            Ok(found) => this.modlists = found,
            Err(e) => tracing::warn!("reading the installed modlists: {e:#}"),
        });
    }

    /// The game's installed modlists, each with its start button.
    pub(super) fn render_modlists(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.modlists.is_empty() {
            return None;
        }
        let running = self.running(cx);
        let rows = self.modlists.iter().enumerate().map(|(i, list)| {
            let (start, forget) = (list.folder.clone(), list.folder.clone());
            let (title, delete) = (list.title.clone(), list.folder.clone());
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_sm().child(list.title.clone()))
                        .child(muted_xs(list.folder.display().to_string(), cx).truncate()),
                )
                .child(
                    btn_outline(("wj-start", i), t("game.mods.wj_start"))
                        .icon(IconName::Play)
                        .disabled(running)
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.start_modlist(start.clone(), w, cx);
                        })),
                )
                .child(
                    btn_outline(("wj-delete", i), t("game.mods.wj_delete"))
                        .icon(IconName::Trash)
                        .disabled(running)
                        .on_click(cx.listener(move |_, _, w, cx| {
                            Self::confirm_delete_modlist(title.clone(), delete.clone(), w, cx);
                        })),
                )
                .child(
                    btn_ghost(("wj-forget", i), t("game.mods.wj_forget"))
                        .xsmall()
                        .on_click(cx.listener(move |this, _, w, cx| {
                            let (b, id) = (backend(cx), this.id.clone());
                            let folder = forget.clone();
                            run_reporting(
                                w,
                                cx,
                                t("game.mods.wj_failed"),
                                async move { b.forget_wabbajack(&id, folder).await },
                                |(), _, _| {},
                            )
                            .detach();
                        })),
                )
        });
        Some(
            surface_inset(cx)
                .p_3()
                .child(
                    v_flex()
                        .gap_2()
                        .child(div().text_sm().child(t("game.mods.wj_lists")))
                        .children(rows),
                )
                .into_any_element(),
        )
    }

    /// Deleting a list takes its whole folder, so it names it and asks.
    fn confirm_delete_modlist(
        title: String,
        folder: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = folder.display().to_string();
        Self::confirm_action(
            "wj-delete",
            t_args("game.mods.wj_delete_title", &[("name", &title)]),
            t_args("game.mods.wj_delete_desc", &[("path", &path)]),
            t("game.mods.wj_delete"),
            move |this, window, cx| {
                let (b, id, folder) = (backend(cx), this.id.clone(), folder.clone());
                run_reporting(
                    window,
                    cx,
                    t("game.mods.wj_delete_failed"),
                    async move { b.delete_wabbajack(&id, folder).await },
                    |(), window, cx| {
                        notify_success(t("game.mods.wj_deleted"), window, cx);
                    },
                )
                .detach();
            },
            window,
            cx,
        );
    }

    fn start_modlist(&mut self, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let (b, id) = (backend(cx), self.id.clone());
        notify_success(t("game.mods.wj_starting"), window, cx);
        run_reporting(
            window,
            cx,
            t("game.mods.wj_start_failed"),
            async move { b.launch_wabbajack(&id, folder).await },
            |copied, window, cx| {
                if copied > 0 {
                    let count = copied.to_string();
                    let text = t_args("game.mods.wj_copied", &[("count", &count)]);
                    notify_success(text, window, cx);
                }
            },
        )
        .detach();
    }
}
