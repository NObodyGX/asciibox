use cpui::{Color, IconName, Ui, t};

pub struct AjsnCtx {
    split_size: f32,
    code_a: String,
    code_b: String,
}

impl Default for AjsnCtx {
    fn default() -> Self {
        Self {
            split_size: 600.0,
            code_a: String::new(),
            code_b: String::new(),
        }
    }
}
impl AjsnCtx {
    pub fn ui(&mut self, ui: &mut Ui<'_>, clipboard: Option<&mut arboard::Clipboard>) {
        let code_a = &mut self.code_a;
        let code_b = &mut self.code_b;
        let mut paste_requested = false;
        let mut copy_requested = false;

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
                ui.column().w_fill().h_fill().children(|ui| {
                    ui.row().w_fill().h(36.0).gap(4.0).p(4.0).children(|ui| {
                        let theme = ui.theme();
                        let blue = theme.with_accent(Color::hex(0x3b82f6));
                        ui.with_theme(blue, |ui| {
                            if ui.button(t!("format-json")).small().clicked() {
                                match jsonxf::pretty_print(code_a) {
                                    Ok(formatted) => *code_b = formatted,
                                    Err(e) => {
                                        eprintln!("{}: {}", t!("format-error"), e);
                                        *code_b = e.to_string()
                                    }
                                }
                            }
                            if ui.button(t!("min-json")).small().clicked() {
                                match jsonxf::minimize(code_a) {
                                    Ok(formatted) => *code_b = formatted,
                                    Err(e) => {
                                        eprintln!("{}: {}", t!("format-error"), e);
                                        *code_b = e.to_string()
                                    }
                                }
                            }
                        });
                    });

                    ui.stack().w_fill().h_fill().children(|ui| {
                        ui.textarea(code_b).mono().h_fill().w_fill();
                        ui.column()
                            .self_end()
                            .justify_self_end()
                            .m(4.0)
                            .gap(4.0)
                            .children(|ui| {
                                let theme = ui.theme();
                                let blue = theme.with_accent(Color::hex(0x3b82f6));
                                ui.with_theme(blue, |ui| {
                                    if ui
                                        .button("")
                                        .icon(IconName::Copy)
                                        .tooltip(t!("copy"))
                                        .icon_only()
                                        .small()
                                        .clicked()
                                    {
                                        copy_requested = true;
                                    }
                                });
                            });
                    });
                });
            });

        // 闭包已结束，借用释放，这里可以安全操作剪贴板
        if let Some(clip) = clipboard {
            if paste_requested {
                match clip.get_text() {
                    Ok(msg) => self.code_a = msg,
                    Err(e) => eprintln!("error: {e}"),
                }
            }
            if copy_requested {
                let _ = clip.set_text(self.code_b.clone());
            }
        }
    }
}
