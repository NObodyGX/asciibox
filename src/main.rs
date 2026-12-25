pub mod app;
pub mod handler;
pub mod utils;

use app::AsciiboxApp;
use cpui::{FontSpec, Options};

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("asciibox")
            .size(1200, 600)
            .min_size(300, 200)
            .mono_font(FontSpec::Name("LXGW WenKai Mono".into()))
            .font(FontSpec::Name("LXGW WenKai Mono".into())),
        AsciiboxApp::default(),
    )
}
