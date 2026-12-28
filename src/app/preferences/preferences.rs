use cpui::Ui;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use toml::Value;

#[derive(Debug)]
pub struct AppPreferences {
    pub locale: String,
    pub theme: String,
    pub font_size: f32,
    pub show_line_numbers: bool,

    // 修复：将 Sender 的泛型从 AppPreferences 改为 Result<(), String>
    #[allow(dead_code)]
    save_sender: Option<Sender<Result<(), String>>>,
    save_receiver: Option<Receiver<Result<(), String>>>,
}

impl Clone for AppPreferences {
    fn clone(&self) -> Self {
        Self {
            locale: self.locale.clone(),
            theme: self.theme.clone(),
            font_size: self.font_size,
            show_line_numbers: self.show_line_numbers,
            // 通道不克隆，克隆出的副本不需要通道
            save_sender: None,
            save_receiver: None,
        }
    }
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            locale: "zh-CN".to_string(),
            theme: "light".to_string(),
            font_size: 14.0,
            show_line_numbers: true,
            // 补全：初始化通道字段
            save_sender: None,
            save_receiver: None,
        }
    }
}

impl AppPreferences {
    /// 获取配置文件完整路径：~/.config/asciibox/config.toml
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("asciibox").join("config.toml"))
    }

    /// 加载配置（自动使用标准路径）
    pub fn load_default() -> Self {
        match Self::config_path() {
            Some(path) => Self::load(path.to_str().unwrap_or("")),
            None => Self::default(),
        }
    }

    /// 保存配置（自动创建目录）
    pub fn save_default(&self) -> std::io::Result<()> {
        let path = Self::config_path()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "无法获取配置目录"))?;

        // 确保目录存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        self.save(path.to_str().unwrap_or(""))
    }
    /// 从 TOML 文件加载配置
    pub fn load(path: &str) -> Self {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("读取配置文件失败: {}", e);
                return Self::default();
            }
        };
        // 修复：使用 toml::from_str 而不是 content.parse()
        let value: Value = match toml::from_str(&content) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("解析 TOML 失败: {}", e);
                return Self::default();
            }
        };
        let root = match value.as_table() {
            Some(t) => t,
            None => {
                eprintln!("配置文件根节点不是 table");
                return Self::default();
            }
        };

        let mut preference = Self::default();
        if let Some(v) = root.get("locale").and_then(|v| v.as_str()) {
            println!("bbbb");
            preference.locale = v.to_string();
        }
        if let Some(v) = root.get("theme").and_then(|v| v.as_str()) {
            preference.theme = v.to_string();
        }
        if let Some(v) = root.get("font_size").and_then(|v| v.as_float()) {
            preference.font_size = v as f32;
        }
        if let Some(v) = root.get("show_line_numbers").and_then(|v| v.as_bool()) {
            preference.show_line_numbers = v;
        }

        preference
    }

    /// 保存配置到 TOML 文件 (同步方法，供后台线程调用)
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let mut table = toml::map::Map::new();
        table.insert("locale".to_string(), Value::String(self.locale.clone()));
        table.insert("theme".to_string(), Value::String(self.theme.clone()));
        table.insert("font_size".to_string(), Value::Float(self.font_size as f64));
        table.insert(
            "show_line_numbers".to_string(),
            Value::Boolean(self.show_line_numbers),
        );

        let content = toml::to_string_pretty(&Value::Table(table))
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        fs::write(path, content)
    }

    /// 启动后台线程保存配置
    fn spawn_save(&mut self) {
        let (sender, receiver) = mpsc::channel();

        // 1. 先克隆一份 sender 用于主线程保存
        self.save_sender = Some(sender.clone());

        // 2. 将接收端保存到结构体
        self.save_receiver = Some(receiver);

        // 3. 克隆当前配置状态
        let config = self.clone();

        // 4. 将原始的 sender 移动进后台线程
        thread::spawn(move || {
            let result = config.save_default().map_err(|e| e.to_string());
            // 这里的 sender 是移动进来的那个
            let _ = sender.send(result);
        });
    }

    /// 在主循环中轮询后台保存结果
    pub fn poll_save_result(&mut self) {
        if let Some(receiver) = &self.save_receiver {
            // try_recv 是非阻塞的
            if let Ok(result) = receiver.try_recv() {
                if let Err(e) = result {
                    eprintln!("后台保存配置失败: {}", e);
                } else {
                    println!("配置保存成功");
                }
                // 清理通道
                self.save_receiver = None;
                self.save_sender = None;
            }
        }
    }

    /// 渲染设置界面
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        // 每次渲染时检查后台保存结果
        self.poll_save_result();

        ui.dialog("preferences").title("设置").children(|ui| {
            ui.text("语言 / Language").font_bold();
            ui.separator();

            let locales = [("zh-CN", "简体中文"), ("en-US", "English")];
            for (code, display_name) in &locales {
                let label = if self.locale == *code {
                    format!("✓ {}", display_name)
                } else {
                    display_name.to_string()
                };
                if ui.button(&label).w_fill().clicked() {
                    self.locale = code.to_string();
                }
            }

            ui.separator();
            ui.checkbox(&mut self.show_line_numbers, "显示行号");

            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button("关闭").outline().clicked() {
                    // 修复：调用异步保存方法，避免阻塞 UI

                    self.spawn_save();

                    // 修复：关闭的 ID 必须与打开时的 ID 一致 ("preferences")
                    ui.close_dialog("preferences");
                }
            });
        });
    }
}
