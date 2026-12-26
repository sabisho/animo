//! Phase 2 screens and overlays for the Neo-Brutalism v3.2 skin.

pub mod browse;
pub mod detail;
pub mod entities;
pub mod feed;
pub mod my_list;
pub mod overlays;
pub mod schedule;
pub mod settings;
pub mod stats;

pub use browse::browse_view;
pub use detail::detail_view;
pub use entities::{character_view, staff_view, studio_view};
pub use feed::feed_view;
pub use my_list::my_list_view;
pub use overlays::{
    catalog_search_overlay, confirm_delete_list_overlay, cover_lightbox_overlay, edit_entry_overlay,
};
pub use schedule::schedule_view;
pub use settings::settings_view;
pub use stats::stats_view;
