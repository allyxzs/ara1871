use crate::nucleo::demo_items;

pub fn grafico_svg() -> String {
    let mut bars = String::new();
    for (i, it) in demo_items().iter().enumerate() {
        let y = 90 + i * 64;
        let w = (it.score * 6.2) as i64;
        bars.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"19\" fill=\"#e2e8f0\">{}</text>\
             <rect x=\"40\" y=\"{}\" width=\"620\" height=\"16\" rx=\"8\" fill=\"#ffffff22\"/>\
             <rect x=\"40\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"#fb923c\"/>\
             <text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"bold\" fill=\"#facc15\">{:.2}</text>",
            y + 24, it.name, y + 34, y + 34, w, 52 + w, y + 48, it.score));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 520\">\
        <rect width=\"900\" height=\"520\" fill=\"#120d08\"/>\
        <text x=\"40\" y=\"52\" font-family=\"sans-serif\" font-size=\"27\" font-weight=\"bold\" fill=\"#f8fafc\">ARA 1871 · Road Safety Trip Checklist</text>{}</svg>\n", bars)
}
