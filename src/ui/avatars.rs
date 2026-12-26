use crate::domain::Stock;
use crate::ui::{theme::*, View};

impl View {
    /// Draw a clean sector-colored ticker badge for Vietnamese stocks (no external icon requests).
    pub(in crate::ui) fn stock_avatar(&self, stock: &Stock, x: f32, y: f32) {
        let (bg, fg) = match stock.sector.as_str() {
            "Banks" => (0x16314c, 0x7bc7ff),
            "Real Estate" => (0x3c1f24, 0xff9a8b),
            "Food & Beverage" => (0x1d3624, MINT),
            "Technology" => (0x2c2046, 0xc9a6ff),
            "Retail" => (0x3d2e14, GOLD),
            "Travel & Leisure" => (0x17353c, 0x79e2f2),
            "Utilities" | "Oil & Gas" => (0x392516, 0xffb36b),
            _ => (0x262a30, WHITE),
        };
        self.fill(x, y, 48., 48., 13., bg);
        let badge: String = stock.ticker.chars().take(3).collect();
        self.label(badge, x, y + 11., 48., 15., fg, true, 1);
        // Tiny Vietnam flag accent dot at bottom-right
        self.fill(x + 35., y + 35., 14., 14., 7., VN_RED);
        self.fill(x + 40., y + 40., 4., 4., 2., GOLD);
    }
}
