use fluent_static::message_bundle;

#[message_bundle(
    resources = [
        ("l10n/text-zh-CN.ftl", "zh-CN"),
        ("l10n/text-en-US.ftl", "en-US"),
    ],
    default_language = "zh-CN"
)]
pub struct Messages;
