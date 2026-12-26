//! 岛仔的界面语言，在窗口和托盘线程间共享。

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Chinese,
    English,
}

impl Language {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Chinese => "zh-CN",
            Self::English => "en",
        }
    }

    pub(crate) fn parse(value: &str) -> Self {
        match value {
            "en" => Self::English,
            _ => Self::Chinese,
        }
    }
}

#[cfg(not(test))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(not(test))]
static ENGLISH: AtomicBool = AtomicBool::new(false);

// 界面测试可并行运行，语言切换只影响当前测试。
#[cfg(test)]
thread_local! {
    static ENGLISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set(language: Language) {
    let english = language == Language::English;
    #[cfg(not(test))]
    ENGLISH.store(english, Ordering::Relaxed);
    #[cfg(test)]
    ENGLISH.set(english);
}

pub fn is_english() -> bool {
    // English-only fork: the app always shows English; tests still exercise both languages.
    #[cfg(not(test))]
    return true;
    #[cfg(test)]
    ENGLISH.get()
}

#[cfg(not(test))]
static TWELVE_HOUR: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
thread_local! {
    static TWELVE_HOUR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Follows the Time Format setting; the app applies it every frame.
pub fn set_twelve_hour(on: bool) {
    #[cfg(not(test))]
    TWELVE_HOUR.store(on, Ordering::Relaxed);
    #[cfg(test)]
    TWELVE_HOUR.set(on);
}

pub fn is_twelve_hour() -> bool {
    #[cfg(not(test))]
    return TWELVE_HOUR.load(Ordering::Relaxed);
    #[cfg(test)]
    TWELVE_HOUR.get()
}

/// `2 PM` with the 12-hour clock; `None` with the 24-hour clock, where each place has its own short form.
pub fn hour_12(hour: u32) -> Option<String> {
    is_twelve_hour().then(|| format!("{} {}", (hour + 11) % 12 + 1, if hour % 24 < 12 { "AM" } else { "PM" }))
}

/// Shows every `HH:MM` in the text in the chosen format. Times are saved and compared as 24-hour text,
/// so call this only where the text is drawn.
pub fn clock(text: &str) -> String {
    if !is_twelve_hour() { return text.to_owned(); }
    let bytes = text.as_bytes();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let joined = |i: usize| digit(i) || bytes.get(i) == Some(&b':');
    let (mut out, mut copied, mut i) = (String::with_capacity(text.len() + 3), 0, 0);
    while i + 5 <= bytes.len() {
        let time = digit(i) && digit(i + 1) && bytes[i + 2] == b':' && digit(i + 3) && digit(i + 4)
            && !joined(i + 5) && !(i > 0 && joined(i - 1)) && !matches!(text.get(i + 5..i + 8), Some(" AM" | " PM"));
        let hour = if time { u32::from(bytes[i] - b'0') * 10 + u32::from(bytes[i + 1] - b'0') } else { 99 };
        if hour > 24 { i += 1; continue; }
        out.push_str(&text[copied..i]);
        out.push_str(&format!("{}:{} {}", (hour + 11) % 12 + 1, &text[i + 3..i + 5], if hour % 24 < 12 { "AM" } else { "PM" }));
        i += 5;
        copied = i;
    }
    out.push_str(&text[copied..]);
    out
}

/// Reads a typed time such as `18:30`, `6:30 PM` or `6pm` as minutes after midnight.
pub fn parse_clock(text: &str) -> Option<u32> {
    let text = text.trim().to_ascii_lowercase();
    let (digits, pm) = if let Some(rest) = text.strip_suffix("pm") { (rest, Some(true)) }
        else if let Some(rest) = text.strip_suffix("am") { (rest, Some(false)) } else { (text.as_str(), None) };
    let (hour, minute) = digits.trim().split_once([':', '：']).or(pm.map(|_| (digits.trim(), "0")))?;
    let (hour, minute) = (hour.trim().parse::<u32>().ok()?, minute.trim().parse::<u32>().ok()?);
    let hour = match pm {
        Some(pm) if (1..=12).contains(&hour) => hour % 12 + if pm { 12 } else { 0 },
        None if hour < 24 => hour,
        _ => return None,
    };
    (minute < 60).then_some(hour * 60 + minute)
}

#[macro_export]
macro_rules! tr {
    ($chinese:literal, $english:literal $(,)?) => {
        if $crate::locale::is_english() { $english } else { $chinese }
    };
    ($chinese:literal, $english:literal; $($args:tt)*) => {
        if $crate::locale::is_english() {
            format!($english, $($args)*)
        } else {
            format!($chinese, $($args)*)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_24_hour_text_is_shown_in_the_chosen_format() {
        for text in ["12-26 14:30", "09:05", "—"] { assert_eq!(clock(text), text); }
        assert_eq!((hour_12(14), parse_clock("18:30")), (None, Some(18 * 60 + 30)));
        set_twelve_hour(true);
        for (text, shown) in [
            ("00:00", "12:00 AM"), ("09:05", "9:05 AM"), ("12:00", "12:00 PM"), ("23:59", "11:59 PM"), ("24:00", "12:00 AM"),
            ("12-26 14:30", "12-26 2:30 PM"), ("2026-12-26 14:30", "2026-12-26 2:30 PM"), ("08:00–22:00", "8:00 AM–10:00 PM"),
            // Already converted, seconds, dates and ordinary text stay as they are.
            ("10:30 AM", "10:30 AM"), ("14:32:08", "14:32:08"), ("12-26 All day", "12-26 All day"), ("--:--", "--:--"), ("日程 14:30 会议", "日程 2:30 PM 会议"),
        ] {
            assert_eq!(clock(text), shown);
            assert_eq!(clock(&clock(text)), shown, "converting twice must not change it");
        }
        assert_eq!([0, 9, 12, 15, 24].map(|h| hour_12(h).unwrap()), ["12 AM", "9 AM", "12 PM", "3 PM", "12 AM"]);
        for minutes in [0, 5, 545, 720, 725, 1439] {
            let text = clock(&format!("{:02}:{:02}", minutes / 60, minutes % 60));
            assert_eq!(parse_clock(&text), Some(minutes), "{text} must read back");
        }
        for (text, minutes) in [("7pm", Some(1140)), ("7:30 pm", Some(1170)), ("12am", Some(0)), ("19：30", Some(1170)), ("13 PM", None), ("0 AM", None), ("24:00", None), ("7:60", None), ("7", None), ("", None)] {
            assert_eq!(parse_clock(text), minutes, "{text}");
        }
        set_twelve_hour(false);
    }
}
