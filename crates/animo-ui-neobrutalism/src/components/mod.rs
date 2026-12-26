//! Reusable UI components composed over `neo_brutalism_rune` primitives.
//!
//! These stay in `animo-ui-neobrutalism` while their APIs stabilize across all 7 viewports before
//! optional promotion upstream to `neo_brutalism_rune`.

pub mod cast_pair_card;
pub mod controls;
pub mod dossier;
pub mod poster_card;
pub mod top_bar;

pub use cast_pair_card::cast_pair_card;
pub use controls::{managed_dropdown, responsive_tabs};
pub use dossier::{FactAction, kv_row};
pub use poster_card::{
    PosterCardMode, framed_poster_artwork, pager_footer, poster_art_height_dp,
    poster_artwork_borderless, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
pub use top_bar::{icon_settings, top_bar};
