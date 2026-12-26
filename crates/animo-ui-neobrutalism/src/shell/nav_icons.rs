//! Vector nav icons and route navigation item descriptors for `AppShell`.

use animo_core::Route;
use neo_brutalism_rune::{NavItem, snap_dp};
use rune::{Color, El, Shape, el};

fn nav_icon_list(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(vec![[2.5, 4.0], [13.5, 4.0]], w, color)
            .stroke(vec![[2.5, 8.0], [13.5, 8.0]], w, color)
            .stroke(vec![[2.5, 12.0], [13.5, 12.0]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_browse(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![[2.5, 2.5], [7.0, 2.5], [7.0, 7.0], [2.5, 7.0], [2.5, 2.5]],
                w,
                color,
            )
            .stroke(
                vec![
                    [9.0, 2.5],
                    [13.5, 2.5],
                    [13.5, 7.0],
                    [9.0, 7.0],
                    [9.0, 2.5],
                ],
                w,
                color,
            )
            .stroke(
                vec![
                    [2.5, 9.0],
                    [7.0, 9.0],
                    [7.0, 13.5],
                    [2.5, 13.5],
                    [2.5, 9.0],
                ],
                w,
                color,
            )
            .stroke(
                vec![
                    [9.0, 9.0],
                    [13.5, 9.0],
                    [13.5, 13.5],
                    [9.0, 13.5],
                    [9.0, 9.0],
                ],
                w,
                color,
            )
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_schedule(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![
                    [2.5, 4.5],
                    [13.5, 4.5],
                    [13.5, 13.5],
                    [2.5, 13.5],
                    [2.5, 4.5],
                ],
                w,
                color,
            )
            .stroke(vec![[2.5, 7.5], [13.5, 7.5]], w, color)
            .stroke(vec![[5.5, 2.5], [5.5, 5.5]], w, color)
            .stroke(vec![[10.5, 2.5], [10.5, 5.5]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_stats(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(vec![[2.5, 13.5], [13.5, 13.5]], w, color)
            .stroke(vec![[4.5, 13.5], [4.5, 8.5]], w, color)
            .stroke(vec![[8.0, 13.5], [8.0, 3.5]], w, color)
            .stroke(vec![[11.5, 13.5], [11.5, 6.5]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_feed(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![
                    [2.5, 3.5],
                    [13.5, 3.5],
                    [13.5, 10.5],
                    [7.5, 10.5],
                    [4.5, 13.5],
                    [4.5, 10.5],
                    [2.5, 10.5],
                    [2.5, 3.5],
                ],
                w,
                color,
            )
            .view_box(16.0, 16.0),
    )
}

pub(super) fn route_nav_items(origin: Route, compact: bool) -> Vec<NavItem<'static>> {
    let mut items = vec![
        NavItem::new("nav-my-list", "My List", "L", origin == Route::MyList)
            .with_shape(nav_icon_list),
        NavItem::new("nav-browse", "Browse", "B", origin == Route::Browse)
            .with_shape(nav_icon_browse),
        NavItem::new("nav-schedule", "Schedule", "S", origin == Route::Schedule)
            .with_shape(nav_icon_schedule),
        NavItem::new("nav-stats", "Stats", "T", origin == Route::Stats)
            .with_shape(nav_icon_stats),
        NavItem::new("nav-feed", "Feed", "F", origin == Route::Feed).with_shape(nav_icon_feed),
    ];
    if !compact {
        items.push(
            NavItem::new("nav-settings", "Settings", "G", origin == Route::Settings)
                .with_shape(crate::components::icon_settings),
        );
    }
    items
}

