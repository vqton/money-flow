//! Vietnamese number-to-words converter compliant with VAS & Luật Kế toán 88/2015/QH13.

use rust_decimal::RoundingStrategy;
use rust_decimal::prelude::ToPrimitive;

use crate::Money;

const DIGITS: [&str; 10] = [
    "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín",
];

const SCALES: [&str; 6] = ["", "nghìn", "triệu", "tỷ", "nghìn tỷ", "triệu tỷ"];

/// Converts a VND [`Money`] amount into Vietnamese words (`"Một triệu đồng chẵn"`).
///
/// Rounds to 0 decimal places using half-up (`MidpointAwayFromZero`) before formatting.
#[must_use]
pub fn vnd_to_words(amount: Money) -> String {
    let rounded = amount
        .as_decimal()
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    let val = rounded.to_i128().unwrap_or(0);
    i128_to_vnd_words(val)
}

/// Converts a whole-VND `i128` amount into Vietnamese words.
#[must_use]
pub fn i128_to_vnd_words(amount: i128) -> String {
    if amount == 0 {
        return "Không đồng".to_owned();
    }

    let is_negative = amount < 0;
    let mut n = amount.unsigned_abs();

    let mut groups: Vec<u16> = Vec::new();
    while n > 0 {
        groups.push((n % 1000) as u16);
        n /= 1000;
    }

    let mut parts: Vec<String> = Vec::new();
    let len = groups.len();
    for idx in (0..len).rev() {
        let g = groups[idx];
        if g == 0 {
            continue;
        }
        let has_higher = idx < len - 1;
        let group_words = read_three_digits(g, has_higher);
        let scale = SCALES.get(idx).copied().unwrap_or("");
        if scale.is_empty() {
            parts.push(group_words);
        } else {
            parts.push(format!("{group_words} {scale}"));
        }
    }

    let joined = parts.join(" ");
    let full = if is_negative {
        format!("âm {joined} đồng chẵn")
    } else {
        format!("{joined} đồng chẵn")
    };
    capitalize_first(&full)
}

fn read_three_digits(num: u16, read_zero_hundred: bool) -> String {
    let hundreds = (num / 100) as usize;
    let tens = ((num / 10) % 10) as usize;
    let ones = (num % 10) as usize;

    let mut out: Vec<&str> = Vec::new();

    if hundreds > 0 || read_zero_hundred {
        out.push(DIGITS[hundreds]);
        out.push("trăm");
    }

    if tens == 0 {
        if ones > 0 && (hundreds > 0 || read_zero_hundred) {
            out.push("linh");
        }
    } else if tens == 1 {
        out.push("mười");
    } else {
        out.push(DIGITS[tens]);
        out.push("mươi");
    }

    if ones > 0 {
        match ones {
            1 if tens >= 2 => out.push("mốt"),
            4 if tens >= 2 => out.push("tư"),
            5 if tens >= 1 => out.push("lăm"),
            _ => out.push(DIGITS[ones]),
        }
    }

    out.join(" ")
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_zero_and_single_digits() {
        assert_eq!(i128_to_vnd_words(0), "Không đồng");
        assert_eq!(i128_to_vnd_words(5), "Năm đồng chẵn");
    }

    #[test]
    fn reads_teens_and_special_ones() {
        assert_eq!(i128_to_vnd_words(10), "Mười đồng chẵn");
        assert_eq!(i128_to_vnd_words(14), "Mười bốn đồng chẵn");
        assert_eq!(i128_to_vnd_words(15), "Mười lăm đồng chẵn");
        assert_eq!(i128_to_vnd_words(21), "Hai mươi mốt đồng chẵn");
        assert_eq!(i128_to_vnd_words(24), "Hai mươi tư đồng chẵn");
        assert_eq!(i128_to_vnd_words(25), "Hai mươi lăm đồng chẵn");
    }

    #[test]
    fn reads_hundreds_millions_and_linh() {
        assert_eq!(i128_to_vnd_words(105), "Một trăm linh năm đồng chẵn");
        assert_eq!(i128_to_vnd_words(1_000_000), "Một triệu đồng chẵn");
        assert_eq!(
            i128_to_vnd_words(1_000_005),
            "Một triệu không trăm linh năm đồng chẵn"
        );
        assert_eq!(
            i128_to_vnd_words(1_234_567_890),
            "Một tỷ hai trăm ba mươi tư triệu năm trăm sáu mươi bảy nghìn tám trăm chín mươi đồng chẵn"
        );
    }

    #[test]
    fn reads_negative_and_rounds_money_half_up() {
        assert_eq!(i128_to_vnd_words(-50_000), "Âm năm mươi nghìn đồng chẵn");
        let m = Money::parse_exact("1000.50").expect("decimal");
        assert_eq!(vnd_to_words(m), "Một nghìn không trăm linh một đồng chẵn");
    }
}
