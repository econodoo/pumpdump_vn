//! Catalog helpers mapping VN30 stocks and sector filter groups.

use crate::domain::Stock;

pub const SECTOR_FILTERS: &[&str] = &[
    "All",
    "Banks",
    "Real Estate",
    "Food & Bev",
    "Tech & Retail",
    "Energy & Ind.",
    "Travel",
];

pub fn matches_sector_filter(stock: &Stock, filter_index: usize) -> bool {
    match filter_index {
        0 => true,
        1 => stock.sector == "Banks",
        2 => stock.sector == "Real Estate",
        3 => stock.sector == "Food & Beverage",
        4 => matches!(stock.sector.as_str(), "Technology" | "Retail"),
        5 => matches!(
            stock.sector.as_str(),
            "Utilities" | "Basic Resources" | "Chemicals" | "Oil & Gas"
        ),
        6 => stock.sector == "Travel & Leisure",
        _ => true,
    }
}

pub fn matches_query(stock: &Stock, query: &str) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    let q_lower = q.to_ascii_lowercase();
    stock.ticker.to_ascii_lowercase().contains(&q_lower)
        || stock.name.to_ascii_lowercase().contains(&q_lower)
        || stock.company_name.to_ascii_lowercase().contains(&q_lower)
        || stock.sector.to_ascii_lowercase().contains(&q_lower)
}
