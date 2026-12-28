pub mod app;
pub mod handler;
pub mod utils;

use app::AsciiboxApp;
use cpui::{FontSpec, Options, t};

use cpui::i18n::Translations;

fn translations() -> Translations {
    Translations::new()
        .add("en-US", include_str!("../data/l10n/app-en-US.ftl"))
        .add("zh-CN", include_str!("../data/l10n/app-zh-CN.ftl"))
}

fn main() -> Result<(), cpui::Error> {
    translations().install();

    let app = AsciiboxApp::default();
    let locale = match app.preference.locale.as_str() {
        "zh-CN" => "zh-CN",
        "en-US" => "en-US",
        _ => "en-US",
    };
    cpui::i18n::set_language(locale);
    cpui::run(
        Options::new(t!("app-title").to_string())
            .size(1200, 600)
            .min_size(300, 200)
            .mono_font(FontSpec::Name("LXGW WenKai Mono".into()))
            .font(FontSpec::Name("LXGW WenKai Mono".into())),
        app,
    )
}
