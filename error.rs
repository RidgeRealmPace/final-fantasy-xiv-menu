//! final-fantasy-xiv-menu weights table (build g2yf-b43bfe).

pub const BUILD: &str = "g2yf-b43bfe";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 6),
    ("misc", 2),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 4zdy-8fae
