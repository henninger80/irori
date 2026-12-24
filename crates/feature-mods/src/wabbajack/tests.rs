use std::time::{Duration, Instant};

use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext, WindowOptions, px};
use irori_core::{GameId, Paths, Runner};
use irori_mods::wabbajack::Modlist;
use irori_services_mods::wabbajack::{current_run, dismiss_run};

use super::WabbajackView;
use crate::game_mods::helpers::Load;
use crate::ui_tests::setup;

/// The folder picker hands over on the UI thread, which has no Tokio runtime;
/// and a finished run must not hide a list's page opened after it.
#[gpui::test]
fn a_finished_run_does_not_hide_a_lists_page(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(crate::init);
    // The game is not in the library, so nothing asks the network.
    let game = GameId::new(Runner::Gog, "wabbajack-regression");
    let (handle, view) = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| WabbajackView::new(game, false, window, cx))
        })
        .expect("open window")
    });
    let list = Modlist {
        image: None,
        summary: String::new(),
        tags: Vec::new(),
        website: None,
        discord: None,
        id: "repo/list".into(),
        title: "List".into(),
        author: String::new(),
        version: String::new(),
        game: "skyrimspecialedition".into(),
        readme: None,
        download_bytes: 0,
        installed_bytes: 0,
    };
    let folder = Paths::get().data.join("wabbajack-lists");
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |v, cx| v.start(&list, folder, window, cx));
    })
    .expect("update window");
    // Without a Nexus key the run ends at once, before any download.
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        std::thread::sleep(Duration::from_millis(10));
        cx.run_until_parked();
        if let Some(outcome) = current_run().and_then(|r| r.status().outcome) {
            assert!(outcome.is_err_and(|e| e.contains("API key")));
            break;
        }
        assert!(Instant::now() < deadline, "the run never ended");
    }
    let other = Modlist {
        // Not a gallery id, so reading its files asks no server.
        id: "other".into(),
        ..list.clone()
    };
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |v, cx| {
            v.show_list(other, window, cx);
            assert!(!v.shows_run(), "the run hides the list's page");
        });
    })
    .expect("update window");
    dismiss_run();
}

/// The virtualized rows take their height from the tiles; tiles without a
/// height of their own end up on top of each other.
#[gpui::test]
fn the_rows_of_tiles_do_not_overlap(cx: &mut TestAppContext) {
    check_rows(cx, false);
}

#[gpui::test]
fn the_tiles_in_the_store_are_laid_out_in_rows(cx: &mut TestAppContext) {
    check_rows(cx, true);
}

fn check_rows(cx: &mut TestAppContext, embedded: bool) {
    setup(cx);
    cx.update(crate::init);
    let game = GameId::new(Runner::Gog, "wabbajack-layout");
    let list = |n: usize| Modlist {
        image: None,
        summary: String::new(),
        tags: Vec::new(),
        website: None,
        discord: None,
        id: format!("repo/{n}"),
        title: format!("List {n}"),
        author: "Author".into(),
        version: "1".into(),
        game: "skyrimspecialedition".into(),
        readme: None,
        download_bytes: 1,
        installed_bytes: 2,
    };
    let (handle, view) = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| WabbajackView::new(game, embedded, window, cx))
        })
        .expect("open window")
    });
    // Let the backend answer for the unknown game first, then put lists in.
    let deadline = Instant::now() + Duration::from_secs(10);
    while cx.update(|cx| view.read(cx).lists.ready().is_none() && !view.read(cx).failed()) {
        std::thread::sleep(Duration::from_millis(10));
        cx.run_until_parked();
        assert!(Instant::now() < deadline, "the gallery never answered");
    }
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.lists = Load::Ready((0..12).map(list).collect());
            v.run = None;
            cx.notify();
        });
    });
    let mut cx = VisualTestContext::from_window(handle, cx);
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let first = cx.debug_bounds("wj-tile-0").expect("first tile");
    let beside = cx.debug_bounds("wj-tile-1").expect("second tile");
    assert!(first.size.height > px(150.), "tile too flat: {first:?}");
    assert!(beside.left() >= first.right(), "not side by side");
    // The store's pane may hold more columns than the dialog.
    let below = (2..5)
        .filter_map(|n| cx.debug_bounds(Box::leak(format!("wj-tile-{n}").into_boxed_str())))
        .find(|tile| tile.left() == first.left())
        .expect("tile in the second row");
    assert!(
        below.top() >= first.bottom(),
        "rows overlap: {first:?} and {below:?}"
    );
}
