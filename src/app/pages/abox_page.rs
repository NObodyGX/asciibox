use crate::handler::abox::{FontConfig, d2_to_png_bytes, d2_to_svg_bytes};
use cpui::{Bitmap, Color, IconName, Ui, t};
use std::fs;

enum PreviewState {
    None,
    Success(Bitmap),
    Error(String),
}

pub struct AboxCtx {
    split_size: f32,
    code_a: String,
    code_b: String,
    preview: PreviewState,
}

impl Default for AboxCtx {
    fn default() -> Self {
        Self {
            split_size: 600.0,
            code_a: String::new(),
            code_b: String::new(),
            preview: PreviewState::None,
        }
    }
}

impl AboxCtx {
    pub fn ui(&mut self, ui: &mut Ui<'_>, clipboard: Option<&mut arboard::Clipboard>) {
        let code_a = &mut self.code_a;
        let code_b = &mut self.code_b;
        let preview = &mut self.preview;
        let mut paste_requested = false;

        ui.resizable(&mut self.split_size)
            .min(200.0)
            .max(800.0)
            .first(|ui| {
                ui.stack().w_fill().h_fill().children(|ui| {
                    ui.textarea(code_a).mono().h_fill().w_fill();
                    ui.column()
                        .self_end()
                        .justify_self_end()
                        .m(4.0)
                        .gap(4.0)
                        .children(|ui| {
                            let green_theme = ui.theme().with_accent(Color::hex(0x22c55e));
                            ui.with_theme(green_theme, |ui| {
                                let btn = ui
                                    .button("")
                                    .icon(IconName::Play)
                                    .tooltip("transform")
                                    .icon_only()
                                    .small();
                                let btn = if code_a.len() > 0 {
                                    btn.primary()
                                } else {
                                    btn.disabled(true)
                                };
                                if btn.clicked() {
                                    if code_a.len() <= 0 {
                                        return;
                                    }
                                    let code = code_a.clone();
                                    let fonts = FontConfig::from_dir(
                                        "/usr/share/fonts/truetype/maple-mono",
                                    );

                                    *code_b = match d2_to_svg_bytes(&code, Some(&fonts)) {
                                        Ok(svg_bytes) => String::from_utf8(svg_bytes)
                                            .unwrap_or_else(|_| "SVG 编码异常".to_string()),
                                        Err(e) => format!("SVG 转换失败: {e}"),
                                    };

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
                            if ui
                                .button("")
                                .icon(IconName::Trash)
                                .tooltip("clear")
                                .icon_only()
                                .small()
                                .clicked()
                            {
                                code_a.clear();
                                code_b.clear();
                                *preview = PreviewState::None;
                            }
                            if ui
                                .button("")
                                .icon(IconName::UploadLine)
                                .tooltip(t!("paste"))
                                .icon_only()
                                .small()
                                .clicked()
                            {
                                paste_requested = true;
                            }
                        });
                });
            })
            .second(|ui| {
                ui.stack().w_fill().h_fill().children(|ui| {
                    ui.textarea(code_b).mono().h_fill().w_fill();
                    ui.column()
                        .self_end()
                        .justify_self_end()
                        .m(4.0)
                        .gap(4.0)
                        .children(|ui| {
                            let t = ui.theme();
                            let blue = t.with_accent(Color::hex(0x3b82f6));
                            ui.with_theme(blue, |ui| {
                                let preview_btn = ui
                                    .button("")
                                    .icon(IconName::Image)
                                    .tooltip("preview")
                                    .icon_only()
                                    .small()
                                    .primary()
                                    .response();

                                if ui
                                    .button("")
                                    .icon(IconName::Save)
                                    .tooltip("save")
                                    .icon_only()
                                    .small()
                                    .clicked()
                                {
                                    if code_b.is_empty() {
                                        *preview = PreviewState::Error(
                                            "SVG 内容为空，请先生成".to_string(),
                                        );
                                    } else {
                                        match fs::write("output.svg", code_b.as_bytes()) {
                                            Ok(_) => {
                                                *preview = PreviewState::Error(
                                                    "已保存到 output.svg".to_string(),
                                                );
                                            }
                                            Err(e) => {
                                                *preview =
                                                    PreviewState::Error(format!("保存失败: {e}"));
                                            }
                                        }
                                    }
                                }

                                ui.popover(&preview_btn).children(|ui| match preview {
                                    PreviewState::Success(bitmap) => {
                                        let (rw, rh) = bitmap.size();
                                        let max_w = 600.0;
                                        let max_h = ui.window_size().1 - 60.0;
                                        let scale =
                                            (max_w / rw as f32).min(max_h / rh as f32).min(1.0);
                                        ui.image(bitmap).w(rw as f32 * scale).h(rh as f32 * scale);
                                    }
                                    PreviewState::Error(msg) => {
                                        ui.text(format!("⚠ {msg}")).muted();
                                    }
                                    PreviewState::None => {
                                        ui.text("暂无可预览的内容").muted();
                                    }
                                });
                            });
                        });
                });
            });
        if let Some(clip) = clipboard {
            if paste_requested {
                match clip.get_text() {
                    Ok(msg) => self.code_a = msg,
                    Err(e) => eprintln!("error: {e}"),
                }
            }
        }
    }
}
