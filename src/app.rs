//! Top-level application state and the root view.

use smudge::prelude::*;

/// The application state the window keeps while it runs. State that
/// changes lives in signals, which the view reads.
pub struct App;

impl App {
    /// Window title and human-readable app name.
    pub const TITLE: &str = "App Template";

    /// Application id. It names the desktop entry on Linux, so the
    /// compositor can match the window to its icon.
    pub const ID: &str = "app-template";

    /// Builds the window's contents from the state.
    pub fn view(&self) -> AnyElement {
        column()
            .padding(px(16.0))
            .child(label(Self::TITLE).font_size(22.0))
            .into_any()
    }
}
