

use cpui::{Bitmap, Color, Ui};
use crate::handler::transform_d2_svg;
use crate::utils::svg_to_bitmap;


pub struct AboxCtx {
    split_size: f32,
    code_a: String,
    code_b: String,
    preview: Option<Bitmap>, // SVG 渲染出的位图，用于预览
    show_dialog: bool,       // 是否显示 SVG 预览弹窗
}

impl Default for AboxCtx {
    fn default() -> Self {
        Self {
            split_size: 600.0,
            code_a: String::new(),
            code_b: String::new(),
            preview: None,
            show_dialog: false,
        }
    }
}

impl AboxCtx {
    /// 页面自己的 UI 构造，直接访问自己的字段，不需要外部传 app
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let code_a = &mut self.code_a;
        let code_b = &mut self.code_b;
        let preview = &mut self.preview;
        let show_dialog = &mut self.show_dialog;
        ui.resizable(&mut self.split_size)
            .min(0.0)
            .max(800.0)
            .first(|ui| {
                ui.stack().w_fill().h_fill().children(|ui| {
                    ui.textarea(code_a).mono().no_wrap().h_fill();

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
                                    match transform_d2_svg(code) {
                                        Ok(svg) => {
                                            *code_b = svg.clone();
                                            match svg_to_bitmap(&svg) {
                                                Ok(bmp) => *preview = Some(bmp),
                                                Err(e) => {
                                                    eprintln!("{e}");
                                                    *preview = None;
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            eprintln!("转换失败: {e}");
                                            *code_b = format!("转换失败: {e}");
                                            *preview = None;
                                        }
                                    }
                                }
                            });
                            if ui.button("清空").small().clicked() {
                                code_a.clear();
                                code_b.clear();
                                *preview = None;
                            }
                        });
                });
            })
            .second(|ui| {
                ui.column().fill().children(|ui| {
                    // 标题 + “显示”按钮
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.text("svgbob").muted();
                        if ui.button("显示").small().clicked() {
                            println!("hahah");
                        }
                    });
                    ui.textarea(code_b).mono().no_wrap().h_fill();
                });
            });
    }
}
