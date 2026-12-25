use d2_little;

/// 将 D2 源码转换为 SVG 字符串
///
/// # 参数
/// - `d2_source`: D2 图描述源码，如 `"a -> b"`
///
/// # 返回
/// - `Ok(String)`: 生成的 SVG 字符串
/// - `Err(...)`: 解析或渲染失败时返回底层错误
pub fn transform_d2_svg(d2_source: String) -> Result<String, Box<dyn std::error::Error>> {
    let svg_bytes: Vec<u8> = d2_little::d2_to_svg(&d2_source)?;
    let svg_string = String::from_utf8(svg_bytes)?;
    Ok(svg_string)
}
