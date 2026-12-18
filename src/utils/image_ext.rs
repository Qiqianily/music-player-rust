use gpui_kit::ImageFormat;

/// 根据字节流头部的魔数（Magic Bytes）推断图片格式。
/// 如果无法识别，默认回退为 JPEG（B站最常见的图片格式）。
pub fn guess_image_format(bytes: &[u8]) -> ImageFormat {
    try_guess_image_format(bytes).unwrap_or(ImageFormat::Jpeg)
}

/// 根据字节流头部的魔数推断图片格式，无法识别返回 None。
/// 调用方可据此过滤 HTML 错误页等非图片数据。
pub fn try_guess_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else if bytes.starts_with(b"BM") {
        Some(ImageFormat::Bmp)
    } else if bytes.starts_with(b"II\x2a\x00") || bytes.starts_with(b"MM\x00\x2a") {
        Some(ImageFormat::Tiff)
    } else if bytes.starts_with(b"<svg") || bytes.starts_with(b"<?xml") {
        Some(ImageFormat::Svg)
    } else {
        None
    }
}
