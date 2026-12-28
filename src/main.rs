pub mod app;
pub mod handler;
pub mod utils;

use app::{AsciiboxApp, Messages};
use cpui::{FontSpec, Options};
use fluent_static::MessageBundle;

fn main() -> Result<(), cpui::Error> {
    let app = AsciiboxApp::default();
    println!("locale: {}", app.preference.locale);
    let messages = Messages::get(&app.preference.locale).unwrap_or_default();
    cpui::run(
        Options::new(messages.app_title().to_string())
            .size(1200, 600)
            .min_size(300, 200)
            .mono_font(FontSpec::Name("LXGW WenKai Mono".into()))
            .font(FontSpec::Name("LXGW WenKai Mono".into())),
        app,
    )
}
