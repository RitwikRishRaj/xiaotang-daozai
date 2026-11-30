//! Indian scripts to Hinglish-style Latin letters ("tere ton meri na nazar").
//! Devanagari, Bengali, Gurmukhi, Gujarati, Odia, Tamil, Telugu, Kannada and Malayalam share one
//! 128-character Unicode layout (the same sound sits at the same offset), so one table covers all nine.

const FIRST: u32 = 0x900;
const LAST: u32 = 0xD7F;
const BENGALI: u32 = 0x980;
const GURMUKHI: u32 = 0xA00;
const GUJARATI: u32 = 0xA80;
const MALAYALAM: u32 = 0xD00;

/// Offsets 0x04..=0x14; vowel signs 0x3E..=0x4C reuse it from index 2 ("aa").
const VOWELS: [&str; 17] = ["a", "a", "aa", "i", "ee", "u", "oo", "ri", "li", "e", "e", "e", "ai", "o", "o", "o", "au"];
/// Offsets 0x15..=0x39. Retroflex and dental t/d are written the same way, as Hinglish does.
const CONSONANTS: [&str; 37] = [
    "k", "kh", "g", "gh", "n", "ch", "chh", "j", "jh", "n", "t", "th", "d", "dh", "n", "t", "th", "d", "dh", "n",
    "n", "p", "ph", "b", "bh", "m", "y", "r", "r", "l", "l", "zh", "v", "sh", "sh", "s", "h",
];

#[derive(Clone, Copy)]
enum Kind {
    Consonant(&'static str),
    Vowel(&'static str),
    Sign(&'static str),
    /// A sound with no vowel after it: Malayalam chillu letters, digits, om.
    Bare(&'static str),
    Virama,
    Nukta,
    Nasal,
    Visarga,
    Addak,
    Skip,
}

fn kind(block: u32, offset: u32) -> Kind {
    use Kind::*;
    let at = offset as usize;
    match (block, offset) {
        (GURMUKHI, 0x70) => Nasal,
        (GURMUKHI, 0x71) => Addak,
        (GURMUKHI, 0x74) => Bare("ik onkar"),
        (BENGALI, 0x4E) => Bare("t"),
        (BENGALI, 0x70) => Consonant("r"),
        (BENGALI, 0x71) => Consonant("w"),
        (MALAYALAM, 0x54..=0x56) => Bare(["m", "y", "l"][at - 0x54]),
        (MALAYALAM, 0x7A..=0x7F) => Bare(["n", "n", "r", "l", "l", "k"][at - 0x7A]),
        (_, 0x00..=0x02) => Nasal,
        (_, 0x03) => Visarga,
        (_, 0x04..=0x14) => Vowel(VOWELS[at - 0x04]),
        (_, 0x15..=0x39) => Consonant(CONSONANTS[at - 0x15]),
        (_, 0x3C) => Nukta,
        (_, 0x3E..=0x4C) => Sign(VOWELS[at - 0x3C]),
        (_, 0x4D) => Virama,
        (_, 0x50) => Bare("om"),
        (_, 0x58..=0x5F) => Consonant(["q", "kh", "gh", "z", "r", "rh", "f", "y"][at - 0x58]),
        (_, 0x60) => Vowel("ri"),
        (_, 0x61) => Vowel("li"),
        (_, 0x62..=0x63) => Sign("li"),
        (_, 0x66..=0x6F) => Bare(["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"][at - 0x66]),
        _ => Skip,
    }
}

/// One spoken unit: consonant, then vowel. `schwa` marks the unwritten "a" that Hindi-like languages often drop.
struct Syllable { consonant: &'static str, vowel: &'static str, schwa: bool, tail: &'static str, double: bool }

pub(crate) fn is_indic(c: char) -> bool { (FIRST..=LAST).contains(&(c as u32)) }

/// Returns the text unchanged (no allocation beyond the copy) when it has no Indian script.
pub(crate) fn to_latin(text: &str) -> String {
    if !text.chars().any(is_indic) { return text.to_owned(); }
    let mut out = String::with_capacity(text.len());
    let mut word: Vec<Syllable> = Vec::new();
    let (mut block, mut addak) = (0, false);
    for c in text.chars() {
        // Zero-width joiners only pick glyph shapes.
        if matches!(c, '\u{200C}' | '\u{200D}') { continue; }
        if !is_indic(c) { flush(&mut word, block, &mut out); out.push(c); continue; }
        let code = c as u32;
        if word.is_empty() { block = code & !0x7F; }
        match kind(code & !0x7F, code & 0x7F) {
            Kind::Consonant(consonant) => { word.push(Syllable { consonant, vowel: "a", schwa: true, tail: "", double: addak }); addak = false; }
            Kind::Vowel(vowel) => word.push(Syllable { consonant: "", vowel, schwa: false, tail: "", double: false }),
            Kind::Bare(text) => word.push(Syllable { consonant: text, vowel: "", schwa: false, tail: "", double: false }),
            Kind::Sign(vowel) => match word.last_mut() {
                Some(last) if last.schwa => { last.vowel = vowel; last.schwa = false; }
                _ => word.push(Syllable { consonant: "", vowel, schwa: false, tail: "", double: false }),
            },
            Kind::Virama => if let Some(last) = word.last_mut() { last.vowel = ""; last.schwa = false; },
            Kind::Nukta => if let Some(last) = word.last_mut() {
                last.consonant = match last.consonant { "k" => "q", "g" => "gh", "j" => "z", "ph" => "f", "d" => "r", "dh" => "rh", "s" => "sh", other => other };
            },
            Kind::Nasal => if let Some(last) = word.last_mut() { last.tail = "n"; },
            Kind::Visarga => if let Some(last) = word.last_mut() { last.tail = "h"; },
            Kind::Addak => addak = true,
            Kind::Skip => {}
        }
    }
    flush(&mut word, block, &mut out);
    out
}

fn flush(word: &mut Vec<Syllable>, block: u32, out: &mut String) {
    let Some(last) = word.len().checked_sub(1) else { return };
    // Hindi, Bengali, Punjabi and Gujarati drop the unwritten "a" at the end of a word, and between
    // a vowel and a consonant+vowel ("samajhana" -> "samajhna"). South Indian languages and Odia keep it.
    if block <= GUJARATI {
        if last > 0 && word[last].schwa { word[last].vowel = ""; }
        for i in (1..last).rev() {
            if word[i].schwa && word[i].tail.is_empty() && !word[i - 1].vowel.is_empty() && !word[i + 1].consonant.is_empty() && !word[i + 1].vowel.is_empty() {
                word[i].vowel = "";
            }
        }
    }
    // Hinglish ends words with a short spelling: "mera", "meri", not "meraa", "meree".
    match word[last].vowel { "aa" if word[last].tail.is_empty() => word[last].vowel = "a", "ee" => word[last].vowel = "i", _ => {} }
    for i in 0..word.len() {
        let s = &word[i];
        if s.double { out.push_str(&s.consonant[..1.min(s.consonant.len())]); }
        out.push_str(s.consonant);
        out.push_str(s.vowel);
        let labial = word.get(i + 1).is_some_and(|next| matches!(next.consonant.as_bytes().first(), Some(b'p' | b'b' | b'm')));
        out.push_str(if s.tail == "n" && labial { "m" } else { s.tail });
    }
    word.clear();
}

#[cfg(test)]
mod tests {
    use super::to_latin;

    #[test]
    fn indian_scripts_become_readable_latin() {
        // Punjabi line from LRCLIB's "For A Reason" (Karan Aujla).
        assert_eq!(to_latin("ਤੇਰੇ ਤੋਂ ਮੇਰੀ ਨਾ ਨਜ਼ਰ ਲਹਿੰਦੀ"), "tere ton meri na nazar lahindi");
        assert_eq!(to_latin("ਪੱਕਾ"), "pakka");
        // Hindi: word-final and middle "a" dropped, nasal before b becomes m.
        assert_eq!(to_latin("दिल तुम्हारा समझना"), "dil tumhaara samajhna");
        assert_eq!(to_latin("अंबर"), "ambar");
        assert_eq!(to_latin("मैं"), "main");
        // Same table, other scripts.
        assert_eq!(to_latin("আমার"), "aamaar");
        assert_eq!(to_latin("நான்"), "naan");
        assert_eq!(to_latin("ప్రేమ"), "prema");
        assert_eq!(to_latin("അവൻ"), "avan");
        // Latin, Chinese and punctuation pass through untouched.
        assert_eq!(to_latin("Baby, ਤੂੰ (yeah) 你好"), "Baby, toon (yeah) 你好");
        assert_eq!(to_latin("plain English"), "plain English");
    }
}
