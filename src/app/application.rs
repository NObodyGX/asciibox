use cpui::{App, Ui};
use super::pages::{ AboxCtx };

#[derive(Clone, Copy, PartialEq)]
enum AsciiboxPage {
    Abox,
    Merd,
    Json,
}

pub struct AsciiboxApp {
    page: AsciiboxPage,
    abox: AboxCtx,
    show_settings: bool,
}

impl Default for AsciiboxApp {
    fn default() -> Self {
        Self {
            page: AsciiboxPage::Abox,
            abox: AboxCtx::default(),
            show_settings: false,
        }
    }
}

impl App for AsciiboxApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {

        ui.row().fill().items_stretch().children(|ui| {
            // ===== 左侧导航栏 =====
            ui.column()
                .w(120.0)
                .h_fill()
                .p(3)
                .gap(4)
                .children(|ui| {
                    if ui.button("Abox").w_fill().clicked() {
                        self.page = AsciiboxPage::Abox;
                    }
                    if ui.button("Mermaid").w_fill().clicked() {
                        self.page = AsciiboxPage::Merd;
                    }
                    if ui.button("Json").w_fill().clicked() {
                        self.page = AsciiboxPage::Json;
                    }

                    ui.spacer();

                    if ui.button("设置").w_fill().clicked() {
                        self.show_settings = true; // 打开设置弹窗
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
                    AsciiboxPage::Abox => {
                        self.abox.ui(ui);
                    }
                    AsciiboxPage::Merd => {
                        ui.heading("个人资料");
                        ui.text("这里是个人资料内容。");
                    }
                    AsciiboxPage::Json => {
                        ui.heading("设置");
                        ui.text("这里是设置内容。");
                    }
                });

        });
    }
}
