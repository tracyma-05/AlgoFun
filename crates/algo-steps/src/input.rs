//! Reads what the user typed. Messages name the field, because several are shown together.

use std::ops::RangeInclusive;

fn is_separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, ',' | '，' | '、' | ';' | '；')
}

pub fn numbers(text: &str, label: &str, count: RangeInclusive<usize>, range: RangeInclusive<i32>) -> Result<Vec<i32>, String> {
    let values = text.split(is_separator).filter(|part| !part.is_empty()).map(|part| parse(part, label, &range)).collect::<Result<Vec<_>, _>>()?;
    if !count.contains(&values.len()) {
        return Err(format!("{label}：需要 {}–{} 个数，现在是 {} 个", count.start(), count.end(), values.len()));
    }
    Ok(values)
}

pub fn number(text: &str, label: &str, range: RangeInclusive<i32>) -> Result<i32, String> {
    parse(text.trim(), label, &range)
}

fn parse(part: &str, label: &str, range: &RangeInclusive<i32>) -> Result<i32, String> {
    let value: i32 = part.parse().map_err(|_| format!("{label}：“{part}”不是整数"))?;
    if range.contains(&value) { Ok(value) } else { Err(format!("{label}：{value} 不在 {}–{} 之间", range.start(), range.end())) }
}

/// Words without spaces in them.
pub fn words(text: &str, label: &str, count: RangeInclusive<usize>, length: RangeInclusive<usize>) -> Result<Vec<String>, String> {
    let words: Vec<String> = text.split(is_separator).filter(|part| !part.is_empty()).map(str::to_string).collect();
    if !count.contains(&words.len()) {
        return Err(format!("{label}：需要 {}–{} 个，现在是 {} 个", count.start(), count.end(), words.len()));
    }
    match words.iter().find(|w| !length.contains(&w.chars().count())) {
        Some(word) => Err(format!("{label}：“{word}”的长度不在 {}–{} 之间", length.start(), length.end())),
        None => Ok(words),
    }
}

/// The characters without the spaces around them.
pub fn letters(text: &str, label: &str, count: RangeInclusive<usize>) -> Result<Vec<char>, String> {
    let chars: Vec<char> = text.trim().chars().filter(|c| !c.is_control()).collect();
    if count.contains(&chars.len()) { Ok(chars) } else { Err(format!("{label}：需要 {}–{} 个字符，现在是 {} 个", count.start(), count.end(), chars.len())) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_lists_with_any_separator() {
        assert_eq!(numbers("3, 1，2、5  -4\n", "数组", 1..=9, -9..=9).unwrap(), [3, 1, 2, 5, -4]);
        assert_eq!(numbers("1 a", "数组", 1..=9, 0..=9).unwrap_err(), "数组：“a”不是整数");
        assert_eq!(numbers("1 10", "数组", 1..=9, 0..=9).unwrap_err(), "数组：10 不在 0–9 之间");
        assert_eq!(numbers("", "数组", 1..=9, 0..=9).unwrap_err(), "数组：需要 1–9 个数，现在是 0 个");
        assert_eq!(letters(" ab c ", "文本", 1..=9).unwrap(), ['a', 'b', ' ', 'c']);
    }
}
