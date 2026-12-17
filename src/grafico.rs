//! Deterministic SVG chart from demo items.
use crate::nucleo::Item;
pub fn svg(items: &[Item]) -> String {
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 420\">\n");
    s += &format!("<rect width=\"900\" height=\"420\" fill=\"#07130c\"/>\n");
    s += &format!("<text x=\"40\" y=\"48\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"bold\" fill=\"#ecfdf5\">ARA 1275 — Internal Training Manager</text>\n");
    for (i, it) in items.iter().enumerate() {
        let y = 84 + i * 62;
        let w = (it.score.clamp(0.0, 100.0) * 5.2) as i64;
        let name: String = it.name.chars().take(44).collect();
        s += &format!("<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#a7c4b5\">{}</text>\n", y, name.replace('&', "&amp;"));
        s += &format!("<rect x=\"40\" y=\"{}\" width=\"520\" height=\"16\" rx=\"8\" fill=\"#ffffff22\"/>\n", y + 8);
        s += &format!("<rect x=\"40\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"#4ade80\"/>\n", y + 8, w);
        s += &format!("<text x=\"580\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"bold\" fill=\"#4ade80\">{:.1}</text>\n", y + 22, it.score);
    }
    s += "</svg>\n"; s
}
