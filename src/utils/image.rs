pub fn svg_to_bitmap(svg: &str) -> Result<cpui::Bitmap, String> {
    // 新版 usvg：Options 不再包含 fontdb，直接用默认配置
    let opt = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();

    // 解析 SVG（新版需要 3 个参数）
    let tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &opt, &resolvers)
        .map_err(|e| format!("SVG 解析失败: {e}"))?;

    // 渲染成 PNG（2 倍缩放，预览更清晰）
    let size = tree.size();
    let scale = 2.0;
    let img_width = (size.width() * scale).ceil() as u32;
    let img_height = (size.height() * scale).ceil() as u32;

    let mut pixmap = resvg::tiny_skia::Pixmap::new(img_width, img_height)
        .ok_or_else(|| "无法创建画布".to_string())?;

    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    // 编码为 PNG，再用 cpui 的 Bitmap 解码
    let png_data = pixmap
        .encode_png()
        .map_err(|e| format!("PNG 编码失败: {e}"))?;

    cpui::Bitmap::from_png(&png_data).map_err(|e| format!("位图解码失败: {e}"))
}
