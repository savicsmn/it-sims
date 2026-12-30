//! Timer SLA dan format waktu `MM:SS`.

/// Format detik menjadi `MM:SS`; sisa waktu dibulatkan ke atas.
pub fn format_mmss(seconds: f32) -> String {
    let total = seconds.max(0.0).ceil() as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}
