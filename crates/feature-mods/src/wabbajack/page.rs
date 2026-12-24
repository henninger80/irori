//! The page of a modlist: its picture, numbers and buttons, then the
//! description and the mods it holds.

use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ObjectFit,
    ParentElement as _, SharedString, Styled as _, StyledImage as _, Window, div, rems,
    uniform_list,
};
use irori_ui::components::{Pill, art_img_cover, physical_width};
use irori_ui::i18n::{t, t_args};
use irori_ui::surface::surface_box;
use irori_ui::theme::UiColors;

use crate::game_mods::{btn_ghost, btn_outline, muted_xs};

/// Height of one mod's row, in rems.
pub(super) const ROW_REMS: f32 = 3.9;

/// Height of the description or mod list below the header, in rems.
pub(super) fn body_height(window: &Window) -> f32 {
    let rem = f32::from(window.rem_size()).max(1.0);
    let height = f32::from(irori_ui::style::visible_size(window).height) / rem;
    (height - 28.0).clamp(10.0, 30.0)
}

/// The non-empty parts, joined for one line.
pub(super) fn joined(parts: &[&str]) -> SharedString {
    let text: Vec<&str> = parts
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect();
    text.join(" · ").into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum PackTab {
    #[default]
    Overview,
    Mods,
}

impl PackTab {
    pub(super) fn render_tabs<V: 'static>(
        self,
        mods: Option<usize>,
        cx: &mut Context<V>,
        pick: fn(&mut V, PackTab, &mut Context<V>),
    ) -> AnyElement {
        let mods_label = match mods {
            Some(n) => t_args(
                "game.mods.pack_tab_mods_count",
                &[("count", &n.to_string())],
            ),
            None => t("game.mods.pack_tab_mods"),
        };
        let tabs = [
            (
                "pack-tab-overview",
                PackTab::Overview,
                t("game.mods.pack_tab_overview"),
            ),
            ("pack-tab-mods", PackTab::Mods, mods_label),
        ];
        h_flex()
            .gap_1p5()
            .children(tabs.into_iter().map(|(id, tab, label)| {
                let button = if self == tab {
                    btn_outline(id, label)
                } else {
                    btn_ghost(id, label)
                };
                button.on_click(cx.listener(move |this, _, _, cx| pick(this, tab, cx)))
            }))
            .into_any_element()
    }
}

pub(super) struct PackHeader {
    pub image: Option<String>,
    pub title: SharedString,
    pub byline: SharedString,
    pub stats: Vec<(IconName, SharedString)>,
    pub tags: Vec<String>,
    /// The first is the install button.
    pub actions: Vec<AnyElement>,
}

pub(super) fn render_header(header: PackHeader, window: &Window, cx: &mut App) -> AnyElement {
    let (width, height) = (rems(16.0), rems(9.0));
    let art = header.image.as_deref().and_then(|url| {
        let w = physical_width(width, window).min(768);
        let h = physical_width(height, window).min(432);
        art_img_cover(url, w, h, false, cx)
    });
    let c = UiColors::of(cx);
    let theme = cx.theme();
    let (radius, mono) = (theme.radius_lg, theme.mono_font_family.clone());
    let picture = div()
        .w(width)
        .h(height)
        .flex_shrink_0()
        .rounded(radius)
        .overflow_hidden()
        .bg(c.muted_bg)
        .child(match art {
            Some(img) => img
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(c.muted)
                .child(Icon::new(IconName::Package).large())
                .into_any_element(),
        });
    let stats = h_flex()
        .flex_wrap()
        .gap_3()
        .text_xs()
        .font_family(mono)
        .text_color(c.muted)
        .children(header.stats.into_iter().map(|(icon, value)| {
            h_flex()
                .gap_1()
                .items_center()
                .child(Icon::new(icon).xsmall())
                .child(value)
        }));
    let info = v_flex()
        .flex_1()
        .min_w(rems(16.0))
        .gap_1p5()
        .child(div().text_xl().font_semibold().child(header.title))
        .child(muted_xs(header.byline, cx))
        .child(stats)
        .child(
            h_flex()
                .flex_wrap()
                .gap_1()
                .children(header.tags.into_iter().map(|tag| Pill::neutral(tag.into()))),
        )
        .child(
            h_flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .pt_1()
                .children(header.actions),
        );
    h_flex()
        .w_full()
        .flex_wrap()
        .items_start()
        .gap_3p5()
        .child(picture)
        .child(info)
        .into_any_element()
}

/// The description (Markdown), scrolling.
pub(super) fn overview_body(key: String, description: &str, height: f32, cx: &App) -> AnyElement {
    let text = (!description.trim().is_empty())
        .then(|| irori_ui::rich_text::rich_text_keyed(key, description));
    surface_box(cx)
        .w_full()
        .h(rems(height))
        .overflow_hidden()
        .child(
            div()
                .size_full()
                .overflow_y_scrollbar()
                .child(v_flex().w_full().gap_3().p_3().text_sm().children(text)),
        )
        .into_any_element()
}

/// One mod of the list.
pub(super) struct ModRow {
    pub image: Option<String>,
    pub name: SharedString,
    pub detail: SharedString,
    pub size: u64,
}

pub(super) fn mod_row(row: ModRow, window: &Window, cx: &mut App) -> AnyElement {
    let art_rems = rems(2.9);
    let px = physical_width(art_rems, window).min(192);
    let art = row
        .image
        .as_deref()
        .and_then(|url| art_img_cover(url, px, px, false, cx));
    let c = UiColors::of(cx);
    let radius = cx.theme().radius;
    h_flex()
        .w_full()
        .h(rems(ROW_REMS))
        .px_3()
        .gap_3()
        .items_center()
        .border_b_1()
        .border_color(c.hairline)
        .child(
            div()
                .w(art_rems)
                .h(art_rems)
                .flex_shrink_0()
                .rounded(radius)
                .overflow_hidden()
                .bg(c.muted_bg)
                .children(art.map(|img| img.size_full().object_fit(ObjectFit::Cover))),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().truncate().text_sm().child(row.name))
                .child(muted_xs(row.detail, cx).truncate()),
        )
        .children(
            (row.size > 0)
                .then(|| muted_xs(irori_core::util::format_bytes(row.size), cx).flex_shrink_0()),
        )
        .into_any_element()
}

/// The virtualized mod list.
pub(super) fn mod_list<V: 'static>(
    id: &'static str,
    count: usize,
    height: f32,
    cx: &mut Context<V>,
    render: impl Fn(&mut V, usize, &mut Window, &mut Context<V>) -> AnyElement + 'static,
) -> AnyElement {
    let list = uniform_list(
        id,
        count,
        cx.processor(move |this, range: std::ops::Range<usize>, window, cx| {
            range.map(|ix| render(this, ix, window, cx)).collect()
        }),
    )
    .size_full();
    surface_box(cx)
        .id((id, 0usize))
        .w_full()
        .h(rems(height))
        .overflow_hidden()
        .child(list)
        .into_any_element()
}
