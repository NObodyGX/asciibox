use std::fs;
use std::io::Read;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::Builder;

/// 字体配置
#[derive(Debug, Clone)]
pub struct FontConfig {
    pub regular: PathBuf,
    pub bold: PathBuf,
    pub italic: PathBuf,
    pub semibold: PathBuf,
}

impl FontConfig {
    pub fn from_dir(dir: impl AsRef<Path>) -> Self {
        let dir = dir.as_ref();
        Self {
            regular: dir.join("MapleMono_NF_CN_Regular.ttf"),
            bold: dir.join("MapleMono_NF_CN_Bold.ttf"),
            italic: dir.join("MapleMono_NF_CN_Italic.ttf"),
            semibold: dir.join("MapleMono_NF_CN_SemiBold.ttf"),
        }
    }
}

pub fn d2_to_svg_bytes(
    code: &str,
    fonts: Option<&FontConfig>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut cmd = Command::new("d2");
    cmd.arg("-");
    if let Some(f) = fonts {
        for path in [&f.regular, &f.bold, &f.italic, &f.semibold] {
            if !path.exists() {
                return Err(format!("字体文件不存在: {}", path.display()).into());
            }
        }
        cmd.arg(format!("--font-regular={}", f.regular.display()));
        cmd.arg(format!("--font-bold={}", f.bold.display()));
        cmd.arg(format!("--font-italic={}", f.italic.display()));
        cmd.arg(format!("--font-semibold={}", f.semibold.display()));
    }
    // 输出目标用 "-" 表示 stdout，d2 会直接输出 SVG 内容
    cmd.arg("-").stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = cmd.spawn()?;
    // 写入 stdin
    child
        .stdin
        .as_mut()
        .ok_or("无法打开子进程 stdin")?
        .write_all(code.as_bytes())?;
    drop(child.stdin.take()); // 关闭 stdin，通知 d2 输入结束
    // 读取 stdout
    let mut output = Vec::new();
    child
        .stdout
        .as_mut()
        .ok_or("无法打开子进程 stdout")?
        .read_to_end(&mut output)?;
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("d2 渲染失败，退出状态: {status}").into());
    }
    Ok(output)
}

/// 将 D2 代码渲染为 PNG 字节流（内存中返回，不落盘）
///
/// - `code`: D2 源码字符串
/// - `fonts`: 可选自定义字体
/// - 返回 `Vec<u8>`，即 PNG 图片的完整二进制数据
pub fn d2_to_png_bytes(
    code: &str,
    fonts: Option<&FontConfig>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let tmp = Builder::new().prefix("d2_").suffix(".png").tempfile()?;
    let path = tmp.path().to_path_buf();

    render_to_file(code, &path, fonts)?;

    // NamedTempFile drop 时会自动删除文件
    Ok(fs::read(&path)?)
}

fn render_to_file(
    code: &str,
    output: &Path,
    fonts: Option<&FontConfig>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::new("d2");
    cmd.arg("-");

    if let Some(f) = fonts {
        for path in [&f.regular, &f.bold, &f.italic, &f.semibold] {
            if !path.exists() {
                return Err(format!("字体文件不存在: {}", path.display()).into());
            }
        }
        cmd.arg(format!("--font-regular={}", f.regular.display()));
        cmd.arg(format!("--font-bold={}", f.bold.display()));
        cmd.arg(format!("--font-italic={}", f.italic.display()));
        cmd.arg(format!("--font-semibold={}", f.semibold.display()));
    }

    cmd.arg(output).stdin(Stdio::piped());

    let mut child = cmd.spawn()?;
    child
        .stdin
        .as_mut()
        .ok_or("无法打开子进程 stdin")?
        .write_all(code.as_bytes())?;

    let status = child.wait()?;
    if !status.success() {
        return Err(format!("d2 渲染失败，退出状态: {status}").into());
    }
    Ok(())
}
