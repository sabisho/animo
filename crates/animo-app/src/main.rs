//! `animo-app` — Thin composition root choosing which swappable UI skin runs `animo-core`.

#![forbid(unsafe_code)]

fn main() {
    #[cfg(feature = "ui-neobrutalism")]
    animo_ui_neobrutalism::run();

    #[cfg(not(feature = "ui-neobrutalism"))]
    compile_error!("Enable at least one UI skin feature (e.g. `ui-neobrutalism`).");
}
