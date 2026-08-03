//! Format wei amounts into decimal ether strings without touching floats.
//!
//! Every value stays an integer and the decimal point is placed by hand, so
//! the output is exact for the whole u128 range.

use std::collections::HashMap;

/// Wei in one ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Denomination names mapped to their decimal exponent.
pub fn unit_index() -> HashMap<&'static str, u32> {
    let mut index = HashMap::new();
    index.insert("wei", 0);
    index.insert("kwei", 3);
    index.insert("mwei", 6);
    index.insert("gwei", 9);
    index.insert("ether", 18);
    index
}

/// Reasons an amount or unit name can be rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FmtError {
    Empty,
    NotNumeric,
    Overflow,
    UnknownUnit,
}

/// Parse a base-10 integer, rejecting signs, decimal points and exponents.
pub fn parse_amount(raw: &str) -> Result<u128, FmtError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(FmtError::Empty);
    }
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FmtError::NotNumeric);
    }
    trimmed.parse::<u128>().map_err(|_| FmtError::Overflow)
}

/// Render `value` with `decimals` places, trimming trailing zeros.
pub fn format_wei(value: u128, decimals: u32) -> String {
    let places = decimals as usize;
    let digits = value.to_string();
    if places == 0 {
        return digits;
    }

    let whole;
    let frac;
    if digits.len() <= places {
        whole = String::from("0");
        frac = format!("{}{}", "0".repeat(places - digits.len()), digits);
    } else {
        let split = digits.len() - places;
        whole = digits[..split].to_string();
        frac = digits[split..].to_string();
    }

    let mut out = String::with_capacity(whole.len() + frac.len() + 1);
    out.push_str(&whole);
    out.push('.');
    out.push_str(&frac);
    trim_trailing_zeros(out)
}

/// Convenience wrapper for the 18-decimal ether rendering.
pub fn format_ether(value: u128) -> String {
    format_wei(value, 18)
}

/// Parse `raw` and render it using the exponent of `unit`.
pub fn convert(raw: &str, unit: &str) -> Result<String, FmtError> {
    let index = unit_index();
    let exponent = *index.get(unit).ok_or(FmtError::UnknownUnit)?;
    let value = parse_amount(raw)?;
    Ok(format_wei(value, exponent))
}

/// Split one CSV record, trimming every field.
pub fn split_record(line: &str) -> Vec<String> {
    line.split(',').map(|field| field.trim().to_string()).collect()
}

fn trim_trailing_zeros(mut text: String) -> String {
    if !text.contains('.') {
        return text;
    }
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}
