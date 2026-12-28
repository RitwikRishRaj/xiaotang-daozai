//! English edition: finds a date and a time anywhere in a typed line ("Submit report tomorrow 3pm").
//! Whatever is left over is the title.
use super::Draft;
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use regex::{Captures, Regex};
use std::sync::LazyLock;

const MONTH: &str = "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?";
/// Marks where a date or time was taken out of the line.
const CUT: char = '\u{0}';

fn regex(pattern: &str) -> Regex { Regex::new(&format!("(?i){pattern}")).unwrap() }

static LEAD: LazyLock<Regex> = LazyLock::new(|| regex(r"^(?:please\s+)?(?:remind me(?:\s+to)?|remember to|don['’]t forget to)\s+"));
static AFTER: LazyLock<Regex> = LazyLock::new(|| regex(r"\bin\s+(?P<n>\d{1,3}|an?|half\s+an)\s*(?:(?P<min>min(?:ute)?s?)|(?P<hour>h(?:ou)?rs?)|(?P<day>days?)|(?P<week>weeks?))\b"));
static DATE: LazyLock<Regex> = LazyLock::new(|| regex(&format!(
    r"\b(?:(?:on|by)\s+)?(?:(?P<y1>20\d\d)-(?P<n1>\d\d)-(?P<d1>\d\d)|(?P<m2>{MONTH})\.?\s+(?P<d2>\d{{1,2}})(?:st|nd|rd|th)?(?:,?\s+(?P<y2>20\d\d))?|(?P<d3>\d{{1,2}})(?:st|nd|rd|th)?\s+(?:of\s+)?(?P<m3>{MONTH})(?:,?\s+(?P<y3>20\d\d))?)\b")));
static DAY: LazyLock<Regex> = LazyLock::new(|| regex(
    r"\b(?P<on>(?:on|by|this)\s+)?(?:(?P<rel>today|tonight|tomorrow|(?:the\s+)?day after tomorrow|next week)|(?P<next>next\s+)?(?P<wd>mon(?:day)?|tue(?:s(?:day)?)?|wed(?:nesday)?|thu(?:r(?:s(?:day)?)?)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?))\b"));
static CLOCK: LazyLock<Regex> = LazyLock::new(|| regex(
    r"(?:(?:\bat|\bby|@)\s*)?\b(?:(?P<h>\d{1,2})(?::(?P<m>[0-5]\d))?\s*(?:(?:-|–|to)\s*(?P<e>\d{1,2})(?::[0-5]\d)?\s*)?(?P<ap>[ap])\.?m\b\.?(?:\s*(?:-|–|to)\s*\d{1,2}(?::[0-5]\d)?\s*[ap]\.?m\b\.?)?|(?P<h24>\d{1,2}):(?P<m24>[0-5]\d)\b(?:\s*[-–]\s*\d{1,2}:[0-5]\d\b)?|(?P<word>noon|midnight)\b)"));
/// "at 5" counts only at the end, or right before a date: "milk at 5 stores" is not a time.
static HOUR: LazyLock<Regex> = LazyLock::new(|| regex(r"\b(?:at|by)\s+(?P<h>\d{1,2})(?P<rest>\s*(?:$|,|\x00))"));
static PART: LazyLock<Regex> = LazyLock::new(|| regex(r"(?:\x00\s*(?:in the\s+)?|\bthis\s+)(?P<part>morning|afternoon|evening|night)\b"));

/// Takes the first match that `keep` accepts out of `text`.
fn take<T>(text: &mut String, pattern: &Regex, keep: impl Fn(&Captures, &str) -> Option<T>) -> Option<T> {
    let (range, value) = pattern.captures_iter(text).find_map(|found| {
        let range = found.get(0)?.range();
        let rest = &text[range.end..];
        // "today's notes" is not a date.
        if rest.starts_with(['\'', '’']) { return None; }
        Some((range, keep(&found, rest)?))
    })?;
    text.replace_range(range, &CUT.to_string());
    Some(value)
}

fn number<T: std::str::FromStr>(found: &Captures, name: &str) -> Option<T> { found.name(name)?.as_str().parse().ok() }

/// `(hour, minute, sure)`; `sure` is false for a bare "at 5".
fn clock(text: &mut String) -> Option<(u32, u32, bool)> {
    take(text, &CLOCK, |found, _| {
        if let Some(word) = found.name("word") { return Some((if word.as_str().eq_ignore_ascii_case("noon") { 12 } else { 0 }, 0, true)); }
        if let Some(hour) = number::<u32>(found, "h24") { return (hour < 24).then_some((hour, number(found, "m24")?, true)); }
        let hour = number::<u32>(found, "h").filter(|hour| (1..=12).contains(hour))?;
        let mut pm = found["ap"].eq_ignore_ascii_case("p");
        // "11-1 PM" starts in the morning.
        if number::<u32>(found, "e").is_some_and(|end| end % 12 < hour % 12) { pm = !pm; }
        Some((hour % 12 + if pm { 12 } else { 0 }, number(found, "m").unwrap_or(0), true))
    }).or_else(|| {
        let found = HOUR.captures(text)?;
        let hour = number::<u32>(&found, "h").filter(|hour| *hour < 24)?;
        let range = found.get(0)?.start()..found.name("rest")?.start();
        text.replace_range(range, &CUT.to_string());
        // A bare 1 to 6 means the afternoon at work.
        Some((if (1..7).contains(&hour) { hour + 12 } else { hour }, 0, false))
    })
}

enum Day { Date(NaiveDate), Weekday(NaiveDate), Tonight(NaiveDate) }

fn day(text: &mut String, today: NaiveDate) -> Option<Day> {
    let dated = take(text, &DATE, |found, _| {
        let month = match number(found, "n1") {
            Some(month) => month,
            None => {
                let name = found.name("m2").or_else(|| found.name("m3"))?.as_str().to_ascii_lowercase();
                1 + ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"].iter().position(|m| name.starts_with(m))? as u32
            }
        };
        let date = ["d1", "d2", "d3"].iter().find_map(|name| number(found, name))?;
        let year = ["y1", "y2", "y3"].iter().find_map(|name| number(found, name));
        let day = NaiveDate::from_ymd_opt(year.unwrap_or(today.year()), month, date)?;
        if year.is_none() && day < today { NaiveDate::from_ymd_opt(today.year() + 1, month, date) } else { Some(day) }
    });
    let named = take(text, &DAY, |found, rest| {
        if let Some(rel) = found.name("rel") {
            let rel = rel.as_str().to_ascii_lowercase();
            return Some(match rel.as_str() {
                "today" => Day::Date(today),
                "tonight" => Day::Tonight(today),
                "tomorrow" => Day::Date(today + Duration::days(1)),
                "next week" => Day::Date(today + Duration::days(7)),
                _ => Day::Date(today + Duration::days(2)),
            });
        }
        let name = &found["wd"];
        // "Sat" and "Sun" are also words, so they need a clue nearby.
        let clue = found.name("on").is_some() || found.name("next").is_some() || dated.is_some()
            || { let rest = rest.trim_start(); rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_digit() || c == '@') || rest.starts_with("at ") };
        if matches!(name.to_ascii_lowercase().as_str(), "sat" | "sun") && !clue { return None; }
        let target = name.parse::<Weekday>().ok()?.num_days_from_monday() as i64;
        let shift = target - i64::from(today.weekday().num_days_from_monday());
        Some(if found.name("next").is_some() { Day::Date(today + Duration::days(shift + 7)) } else { Day::Weekday(today + Duration::days(shift.rem_euclid(7))) })
    });
    dated.map(Day::Date).or(named)
}

/// Whether the text mentions a day, and a clock time.
pub(crate) fn mentions(text: &str) -> (bool, bool) {
    let mut text = text.to_owned();
    (day(&mut text, NaiveDate::default()).is_some(), clock(&mut text).is_some())
}

fn due(text: &mut String, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let today = now.date();
    let mut later = None;
    if let Some((amount, unit)) = take(text, &AFTER, |found, _| {
        let half = found["n"].to_ascii_lowercase().starts_with("half");
        let n = number::<i64>(found, "n").unwrap_or(1);
        let unit = ["min", "hour", "day", "week"].into_iter().position(|unit| found.name(unit).is_some())?;
        if half && unit != 1 { None } else if half { Some((30, 0)) } else { Some((n, unit)) }
    }) {
        match unit {
            0 => return Some(now.with_second(0)? + Duration::minutes(amount)),
            1 => return Some(now.with_second(0)? + Duration::hours(amount)),
            2 => later = Some(today + Duration::days(amount)),
            _ => later = Some(today + Duration::weeks(amount)),
        }
    }
    let found = later.map(Day::Date).or_else(|| day(text, today));
    let time = clock(text);
    let part = take(text, &PART, |found, _| Some(found["part"].to_ascii_lowercase()));
    let part = part.or_else(|| matches!(found, Some(Day::Tonight(_))).then(|| "night".to_owned()));
    if found.is_none() && time.is_none() && part.is_none() { return None; }
    let (base, weekly) = match found { Some(Day::Weekday(day)) => (day, true), Some(Day::Date(day) | Day::Tonight(day)) => (day, false), None => (today, false) };
    let late = matches!(part.as_deref(), Some("afternoon" | "evening" | "night"));
    // Twelve at night belongs to the next day.
    let midnight = part.as_deref() == Some("night") && time.is_some_and(|(hour, ..)| hour % 12 == 0);
    let clock = match time {
        Some((_, minute, _)) if midnight => NaiveTime::from_hms_opt(0, minute, 0)?,
        Some((hour, minute, _)) => NaiveTime::from_hms_opt(if late && (1..12).contains(&hour) { hour + 12 } else { hour }, minute, 0)?,
        None => NaiveTime::from_hms_opt(match part.as_deref() { Some("afternoon") => 14, Some("evening") => 18, Some("night") => 20, _ => 9 }, 0, 0)?,
    };
    let mut due = base.and_time(clock) + Duration::days(i64::from(midnight));
    if due <= now {
        if time.is_none() && base == today && !weekly { due = now.with_minute(0)?.with_second(0)? + Duration::hours(1); }
        else if weekly { due += Duration::days(7); }
        // "at 8" said at 2 PM means tonight.
        else if time.is_some_and(|(hour, _, sure)| !sure && hour < 12) && due + Duration::hours(12) > now { due += Duration::hours(12); }
        else if found.is_none() { due += Duration::days(1); }
    }
    Some(due)
}

pub(crate) fn parse(raw: &str, now: NaiveDateTime) -> Draft {
    let text = LEAD.replace(raw.trim(), "").into_owned();
    let mut rest = text.clone();
    let Some(due) = due(&mut rest, now) else { return Draft { title: text, due: None }; };
    let title = rest.replace(CUT, " ").split_whitespace().collect::<Vec<_>>().join(" ").replace(" ,", ",");
    Draft { title: title.trim_matches([' ', ',', ';', ':', '-', '–', '·', '.']).to_owned(), due: Some(due) }
}

/// A screenshot of an invite or ticket: the day and the time are often on different lines.
pub(crate) fn parse_lines(text: &str, now: NaiveDateTime) -> Draft {
    let lines: Vec<_> = text.lines().map(str::trim).filter(|line| !line.is_empty()).map(|line| (line, mentions(line))).collect();
    // A phone's status bar shows a lone clock at the top, so a time only counts with a day.
    let day = lines.iter().position(|(_, (day, _))| *day);
    let when = day.map(|at| {
        let line = lines[at].0.to_owned();
        if lines[at].1.1 { return line; }
        lines[at + 1..].iter().find(|(_, (_, clock))| *clock).map_or(line.clone(), |(clock, _)| format!("{line} {clock}"))
    });
    let mut draft = when.map_or(Draft { title: String::new(), due: None }, |when| parse(&when, now));
    let named = |line: &str| line.chars().filter(|c| c.is_alphabetic()).count() > 3;
    if day.is_none_or(|at| at > 0) || draft.title.is_empty() {
        if let Some((title, _)) = lines.iter().find(|(line, (day, clock))| !day && !clock && named(line)) { draft.title = (*title).to_owned(); }
    }
    if draft.title.is_empty() { draft.title = lines.first().map_or(String::new(), |(line, _)| (*line).to_owned()); }
    draft
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> (String, String) {
        // 2026-12-22 is a Tuesday.
        let now = NaiveDateTime::parse_from_str("2026-12-22 14:25:30", "%Y-%m-%d %H:%M:%S").unwrap();
        let draft = parse(text, now);
        (draft.title, draft.due.map_or(String::new(), |due| due.format("%m-%d %H:%M").to_string()))
    }

    #[test]
    fn typed_times_become_due_dates() {
        for (text, title, due) in [
            ("Submit report tomorrow 3pm", "Submit report", "12-23 15:00"),
            ("tomorrow at 3:30 pm submit report", "submit report", "12-23 15:30"),
            ("Remind me to call mom tonight", "call mom", "12-22 20:00"),
            ("dinner tonight at 8", "dinner", "12-22 20:00"),
            ("Standup 9:30", "Standup", "12-23 09:30"),
            ("Call mom at 5", "Call mom", "12-22 17:00"),
            ("Meet Sam at 5 tomorrow with slides", "Meet Sam with slides", "12-23 17:00"),
            ("Lunch at noon", "Lunch", "12-23 12:00"),
            ("call back in 20 minutes", "call back", "12-22 14:45"),
            ("stretch in half an hour", "stretch", "12-22 14:55"),
            ("renew pass in 3 days", "renew pass", "12-25 09:00"),
            ("Budget review Friday 10:30am", "Budget review", "12-25 10:30"),
            ("sync next Monday 9:05", "sync", "12-28 09:05"),
            ("Retro on Monday", "Retro", "12-28 09:00"),
            ("Gym sat 7am", "Gym", "12-26 07:00"),
            ("Renew contract Jan 3", "Renew contract", "01-03 09:00"),
            ("Pay rent on 1st of January at 6 pm", "Pay rent", "01-01 18:00"),
            ("Dinner Mon, Dec 28, 2026 7:30 PM", "Dinner", "12-28 19:30"),
            ("Demo tomorrow afternoon", "Demo", "12-23 14:00"),
            ("Workshop tomorrow 3pm-4pm", "Workshop", "12-23 15:00"),
            ("Workshop tomorrow 11-1 PM", "Workshop", "12-23 11:00"),
            ("Flight 12am tomorrow", "Flight", "12-23 00:00"),
            ("Submit tonight at 12", "Submit", "12-23 00:00"),
            ("Submit at midnight tonight", "Submit", "12-23 00:00"),
            ("Call tomorrow night 12:15am", "Call", "12-24 00:15"),
            ("Lunch tomorrow at 12", "Lunch", "12-23 12:00"),
            ("Call dad at 8", "Call dad", "12-22 20:00"),
            ("Team lunch Tuesday 1pm", "Team lunch", "12-29 13:00"),
            ("Ship build 2026-12-31 17:00", "Ship build", "12-31 17:00"),
        ] {
            assert_eq!(at(text), (title.into(), due.into()), "{text}");
        }
    }

    #[test]
    fn ordinary_text_is_not_mistaken_for_a_time() {
        for text in ["Buy milk at 5 stores", "Review today's notes", "25:00 party", "Fix step 3", "Sun cream", "She sat down",
            "Good morning message", "Call Mayor", "Order 12 pens", "13pm test", "Mondays are slow"] {
            assert_eq!(at(text), (text.into(), String::new()), "{text}");
        }
    }

    #[test]
    fn screenshots_use_the_event_time_not_the_status_bar() {
        let now = NaiveDateTime::parse_from_str("2026-12-22 08:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
        for (text, title, due) in [
            ("9:41\nDinner with Sam\nMon, Dec 28\n7:30 PM - 9:00 PM\nBlue Tokai", "Dinner with Sam", "12-28 19:30"),
            ("10:05 AM\nAvatar 3 at PVR\nSat, 26 Dec, 6:15 PM\nScreen 4", "Avatar 3 at PVR", "12-26 18:15"),
            ("Submit report tomorrow 3pm", "Submit report", "12-23 15:00"),
            ("9:41\nShopping list\nMilk", "Shopping list", ""),
        ] {
            let draft = parse_lines(text, now);
            assert_eq!((draft.title.as_str(), draft.due.map_or(String::new(), |due| due.format("%m-%d %H:%M").to_string())), (title, due.into()), "{text}");
        }
    }
}
