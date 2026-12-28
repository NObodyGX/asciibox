use cpui::{Color, Ui};

pub struct AtblCtx {
    split_size: f32,
    code_a: String,
    code_b: String,
}

impl Default for AtblCtx {
    fn default() -> Self {
        Self {
            split_size: 600.0,
            code_a: String::new(),
            code_b: String::new(),
        }
    }
}

impl AtblCtx {
    pub fn name() -> &'static str {
        "Table"
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let code_a = &mut self.code_a;
        let code_b = &mut self.code_b;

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
                            let t = ui.theme();
                            let green = t.with_accent(Color::hex(0x22c55e));
                            ui.with_theme(green, |ui| {
                                if ui.button("转换").small().primary().clicked() {
                                    println!("haha");
                                }
                            });
                            if ui.button("清空").small().clicked() {
                                code_a.clear();
                                code_b.clear();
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
                                if ui.button("复制").small().clicked() {
                                    println!("hahah")
                                }
                            });
                        });
                });
            });
    }
}
