//! grafico.rs — deterministic SVG bar chart (cards per category).
use crate::nucleo::{CATEGORIES, PHRASES};

pub fn grafico_svg(title: &str) -> String {
    let bars: Vec<(&str, usize)> = CATEGORIES
        .iter()
        .map(|c| (*c, PHRASES.iter().filter(|p| p.category == *c).count()))
        .collect();
    let (w, row_h) = (720, 44);
    let h = 70 + bars.len() * row_h;
    let peak = bars.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">\
         <rect width=\"{w}\" height=\"{h}\" rx=\"18\" fill=\"#0d1322\"/>\
         <text x=\"24\" y=\"34\" fill=\"#eef3ff\" font-size=\"19\" font-weight=\"bold\">{title}</text>");
    for (i, (label, value)) in bars.iter().enumerate() {
        let y = 56 + i * row_h;
        let bw = 380 * value / peak;
        s.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#c7d3ea\" font-size=\"15\">{label}</text>\
             <rect x=\"250\" y=\"{y}\" width=\"380\" height=\"20\" rx=\"10\" fill=\"#26324d\"/>\
             <rect x=\"250\" y=\"{y}\" width=\"{bw}\" height=\"20\" rx=\"10\" fill=\"#38bdf8\"/>\
             <text x=\"642\" y=\"{}\" fill=\"#eef3ff\" font-size=\"15\" font-weight=\"bold\">{value}</text>",
            y + 16, y + 16));
    }
    s.push_str("</svg>\n");
    s
}
