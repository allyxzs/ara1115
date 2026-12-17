//! Deterministic SVG: demo sleep bars + mood dots.
use crate::nucleo::demo_checkins;

pub fn grafico_svg() -> String {
    let checkins = demo_checkins();
    let (w, h, base, top) = (920, 420, 350, 80);
    let slot = (w - 80) / checkins.len() as i32;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" font-family=\"sans-serif\">\n<rect width=\"{}\" height=\"{}\" fill=\"#061512\"/>\n<text x=\"24\" y=\"40\" fill=\"#ecfdf5\" font-size=\"22\" font-weight=\"bold\">ARA 1115 · Demo week — sleep hours (bars) and mood 1-5 (dots)</text>\n",
        w, h, w, h
    );
    for (i, c) in checkins.iter().enumerate() {
        let x = 40 + i as i32 * slot;
        let bh = ((base - top) as f64 * c.sleep_hours / 9.0) as i32;
        let color = if c.sleep_hours < 6.0 { "#f9a8d4" } else { "#2dd4bf" };
        out.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\" fill=\"{}\"/>\n",
            x, base - bh, slot - 16, bh, color
        ));
        let mood_y = base - ((base - top) as f64 * c.mood / 5.0) as i32;
        out.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"8\" fill=\"#f9a8d4\" stroke=\"#061512\" stroke-width=\"3\"/>\n",
            x + (slot - 16) / 2, mood_y
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" fill=\"#ecfdf5\" font-size=\"15\" text-anchor=\"middle\">{:.1}h</text>\n",
            x + (slot - 16) / 2, base - bh - 10, c.sleep_hours
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" fill=\"#9fc4b8\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n",
            x + (slot - 16) / 2, base + 24, &c.date[5..]
        ));
    }
    out.push_str("</svg>\n");
    out
}
