
//! Deterministic SVG bar chart of demo evidence scores.
use crate::nucleo::{assess, demo_claims};
pub fn chart_svg() -> String {
    let s = assess(&demo_claims()).unwrap();
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 520\" width=\"900\" height=\"520\">\n");
    out.push_str("<rect width=\"900\" height=\"520\" fill=\"#160a1c\"/>\n");
    out.push_str("<text x=\"40\" y=\"48\" fill=\"#f8fafc\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\">ARA 2083 — evidence score by claim (demo)</text>\n");
    for (i, it) in s.items.iter().enumerate() {
        let y = 90 + i * 68;
        let w = (it.score * 5.2) as i64;
        out.push_str(&format!("<text x=\"40\" y=\"{}\" fill=\"#e2e8f0\" font-family=\"sans-serif\" font-size=\"16\">{}</text>\n", y + 20, it.name));
        out.push_str(&format!("<rect x=\"40\" y=\"{}\" width=\"{}\" height=\"18\" rx=\"9\" fill=\"#e879f9\"/>\n", y + 28, w.max(4)));
        out.push_str(&format!("<text x=\"{}\" y=\"{}\" fill=\"#f0abfc\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"bold\">{:.1} {}</text>\n", 56 + w.max(4), y + 43, it.score, it.grade));
    }
    out.push_str("</svg>\n");
    out
}
