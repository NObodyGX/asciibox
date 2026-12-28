use super::Messages;
use super::pages::{AboxCtx, AjsnCtx, AtblCtx};
use super::preferences::AppPreferences;
use cpui::{App, Ui};
use fluent_static::MessageBundle;

#[derive(Clone, Copy, PartialEq)]
enum AsciiboxPage {
    Abox,
    Atbl,
    AJsn,
}

pub struct AsciiboxApp {
    page: AsciiboxPage,
    abox: AboxCtx,
    ajsn: AjsnCtx,
    atbl: AtblCtx,
    pub preference: AppPreferences,
    pub messages: Messages,
}

impl Default for AsciiboxApp {
    fn default() -> Self {
        let preference = AppPreferences::load_default();
        let messages = Messages::get(&preference.locale).unwrap_or_default();
        Self {
            page: AsciiboxPage::Abox,
            abox: AboxCtx::default(),
            ajsn: AjsnCtx::default(),
            atbl: AtblCtx::default(),
            preference: preference,
            messages: messages,
        }
    }
}

impl App for AsciiboxApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.row().fill().items_stretch().children(|ui| {
            // ===== 左侧导航栏 =====
            ui.column().w(80.0).h_fill().p(3).gap(4).children(|ui| {
                if ui.button(AboxCtx::name()).w_fill().clicked() {
                    self.page = AsciiboxPage::Abox;
                }
                if ui.button(AtblCtx::name()).w_fill().clicked() {
                    self.page = AsciiboxPage::Atbl;
                }
                if ui.button(AjsnCtx::name()).w_fill().clicked() {
                    self.page = AsciiboxPage::AJsn;
                }
                ui.spacer();
                if ui.button("设置").w_fill().clicked() {
                    ui.open_dialog("preferences");
                }
            });
            ui.vertical_separator();
            // ===== 右侧内容容器 =====
            ui.scroll()
                .fill()
                .w_fill()
                .h_fill()
                .p(3)
                .children(|ui| match self.page {
                    AsciiboxPage::Abox => self.abox.ui(ui),
                    AsciiboxPage::Atbl => self.atbl.ui(ui),
                    AsciiboxPage::AJsn => self.ajsn.ui(ui),
                });
        });

        ui.dialog("preferences").title("设置").children(|ui| {
            self.preference.ui(ui, &self.messages);
        });
    }
}
