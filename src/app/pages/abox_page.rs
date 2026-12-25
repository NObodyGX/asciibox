use crate::handler::abox::{FontConfig, d2_to_png_bytes};
use cpui::{Bitmap, Color, Sizing, Ui};

enum PreviewState {
    None,
    Success(Bitmap),
    Error(String),
}

pub struct AboxCtx {
    split_size: f32,
    code_a: String,
    preview: PreviewState,
}

impl Default for AboxCtx {
    fn default() -> Self {
        Self {
            split_size: 600.0,
            code_a: String::new(),
            preview: PreviewState::None,
        }
    }
}

impl AboxCtx {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let code_a = &mut self.code_a;
        let preview = &mut self.preview;
        let split_size = self.split_size;

        ui.resizable(&mut self.split_size)
            .min(200.0)
            .max(800.0)
            .first(|ui| {
                ui.stack().w_fill().h_fill().children(|ui| {
                    ui.textarea(code_a).mono().no_wrap().h_fill().w_fill();
                    ui.column()
                        .self_end()
                        .justify_self_end()
                        .m(4.0)
                        .gap(4.0)
                        .children(|ui| {
                            let t = ui.theme();
                            let green = t.with_accent(Color::hex(0x22c55e));
                            ui.with_theme(green, |ui| {
                                if ui.button("转换").small().primary().clicked() {
                                    let code = code_a.clone();
                                    let fonts = FontConfig::from_dir(
                                        "/usr/share/fonts/truetype/maple-mono",
                                    );
                                    *preview = match d2_to_png_bytes(&code, Some(&fonts)) {
                                        Ok(png_bytes) => match Bitmap::from_png(&png_bytes) {
                                            Ok(bitmap) => PreviewState::Success(bitmap),
                                            Err(e) => {
                                                PreviewState::Error(format!("图片解码失败: {e}"))
                                            }
                                        },
                                        Err(e) => PreviewState::Error(format!("转换失败: {e}")),
                                    };
                                }
                            });
                            if ui.button("清空").small().clicked() {
                                code_a.clear();
                                *preview = PreviewState::None;
                            }
                        });
                });
            })
            .second(|ui| {
                ui.column()
                    .w_fill()
                    .h_fill()
                    .bg(Color::hex(0x2a2a2a))
                    .children(|ui| match preview {
                        PreviewState::None => {
                            ui.text("暂无预览").muted();
                        }
                        PreviewState::Success(bitmap) => {
                            let avail_w = ui.available_width();

                            let (rw, rh) = bitmap.size();
                            let h = avail_w * (rh as f32 / rw as f32);
                            println!("aw: {}, image: {}, {}", avail_w, rw, rh);
                            ui.image(bitmap).w(avail_w).h(h);
                        }
                        PreviewState::Error(msg) => {
                            let t = ui.theme();
                            let red = t.with_accent(Color::hex(0xef4444));
                            ui.with_theme(red, |ui| {
                                ui.column().gap(8).children(|ui| {
                                    ui.text("⚠ 转换出错");
                                    ui.text(msg.clone()).muted();
                                });
                            });
                        }
                    });
            });
    }
}
