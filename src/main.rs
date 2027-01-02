//! A lightweight native desktop app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;

use std::io::Cursor;

use app::App;
use smudge::core::image::Image;
use smudge::prelude::*;

/// Window and taskbar icon, generated from `assets/icon.svg`.
const ICON_PNG: &[u8] = include_bytes!("../assets/icons/256.png");

/// Opens the window. With `--smoke` it closes after its first frame, which
/// CI uses to prove a build starts and renders.
fn main() -> Result<(), PlatformError> {
    let smoke = std::env::args().skip(1).any(|arg| arg == "--smoke");
    let window = WindowAttributes::new()
        .title(App::TITLE)
        .app_id(App::ID)
        .size(Size::new(960.0, 640.0))
        .min_size(Size::new(480.0, 320.0))
        .icon(icon());
    let options = WindowOptions {
        window,
        frame_limit: smoke.then_some(1),
        ..Default::default()
    };
    run_view(options, App, App::view)
}

/// Decodes the bundled icon, which `scripts/icons.sh` writes as 8-bit RGBA.
fn icon() -> Image {
    let mut reader = png::Decoder::new(Cursor::new(ICON_PNG))
        .read_info()
        .expect("the bundled icon is a valid PNG");
    let (width, height) = reader.info().size();
    let mut pixels = vec![0; width as usize * height as usize * 4];
    reader
        .next_frame(&mut pixels)
        .expect("the bundled icon decodes");
    Image::from_straight_rgba(width, height, pixels).expect("the bundled icon is 8-bit RGBA")
}
