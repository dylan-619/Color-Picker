use crate::picker::RgbColor;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    Hex,
    Hex8,
    Rgb,
    Rgba,
    Hsl,
    Hsla,
}

pub fn format_color(color: &RgbColor, format: &ColorFormat) -> String {
    match format {
        ColorFormat::Hex => format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b),
        ColorFormat::Hex8 => format!("#{:02X}{:02X}{:02X}FF", color.r, color.g, color.b),
        ColorFormat::Rgb => format!("rgb({}, {}, {})", color.r, color.g, color.b),
        ColorFormat::Rgba => format!("rgba({}, {}, {}, 1)", color.r, color.g, color.b),
        ColorFormat::Hsl => {
            let (h, s, l) = rgb_to_hsl(color.r, color.g, color.b);
            format!("hsl({}, {}%, {}%)", h, s, l)
        }
        ColorFormat::Hsla => {
            let (h, s, l) = rgb_to_hsl(color.r, color.g, color.b);
            format!("hsla({}, {}%, {}%, 1)", h, s, l)
        }
    }
}

pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u16, u16, u16) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;

    if max == min {
        (0, 0, (l * 100.0).round() as u16)
    } else {
        let d = max - min;
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };

        let mut h = if max == r {
            (g - b) / d + (if g < b { 6.0 } else { 0.0 })
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h /= 6.0;

        ((h * 360.0).round() as u16, (s * 100.0).round() as u16, (l * 100.0).round() as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format() {
        assert_eq!(
            format_color(&RgbColor { r: 0, g: 0, b: 0 }, &ColorFormat::Hex),
            "#000000"
        );
        assert_eq!(
            format_color(&RgbColor { r: 255, g: 255, b: 255 }, &ColorFormat::Hex),
            "#FFFFFF"
        );
        assert_eq!(
            format_color(&RgbColor { r: 58, g: 122, b: 254 }, &ColorFormat::Hex),
            "#3A7AFE"
        );
        assert_eq!(
            format_color(&RgbColor { r: 255, g: 0, b: 0 }, &ColorFormat::Hsl),
            "hsl(0, 100%, 50%)"
        );
    }
}
