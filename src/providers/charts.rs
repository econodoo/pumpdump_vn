use super::Market;

impl Market {
    /// Returns offline closing price history points (reference -> close) in VND.
    pub fn chart(&self, ticker: &str) -> Vec<i64> {
        self.provider.chart(ticker)
    }
}
