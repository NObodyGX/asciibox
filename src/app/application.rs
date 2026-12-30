use super::pages::{AboxCtx, AjsnCtx, AtblCtx};
use super::preferences::AppPreferences;
use cpui::{App, IconName, Ui, t};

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
    clipboard: Option<arboard::Clipboard>,
}

impl Default for AsciiboxApp {
    fn default() -> Self {
        let clipboard = match arboard::Clipboard::new() {
            Ok(p) => Some(p),
            Err(e) => None,
        };
        let preference = AppPreferences::load_default();
        Self {
            page: AsciiboxPage::Abox,
            abox: AboxCtx::default(),
            ajsn: AjsnCtx::default(),
            atbl: AtblCtx::default(),
            preference: preference,
            clipboard: clipboard,
        }
    }
}

impl App for AsciiboxApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.row().fill().items_stretch().children(|ui| {
            // ===== 左侧导航栏 =====
            ui.column().w(80.0).h_fill().p(3).gap(4).children(|ui| {
                if ui.button(t!("dock-abox")).w_fill().clicked() {
                    self.page = AsciiboxPage::Abox;
                }
                if ui.button(t!("dock-atbl")).w_fill().clicked() {
                    self.page = AsciiboxPage::Atbl;
                }
                if ui.button(t!("dock-ajsn")).w_fill().clicked() {
                    self.page = AsciiboxPage::AJsn;
                }
                ui.spacer();
                if ui.button("").icon(IconName::Gear).w_fill().clicked() {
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
                    AsciiboxPage::Abox => self.abox.ui(ui, self.clipboard.as_mut()),
                    AsciiboxPage::Atbl => self.atbl.ui(ui),
                    AsciiboxPage::AJsn => self.ajsn.ui(ui, self.clipboard.as_mut()),
                });
        });

        ui.dialog("preferences")
            .title(t!("app-language-title"))
            .children(|ui| {
                self.preference.ui(ui);
            });
    }
}
