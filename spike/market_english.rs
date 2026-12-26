//! English names and descriptions for market plugins, whose authors mostly write in Chinese.
//!
//! Known plugins are translated in `market_english.json`, so showing one costs a lookup. For newer ones the
//! Translate button on the Plugins page asks MyMemory once and keeps the answers in `market-english.json`.

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, RwLock},
};

static BUILT_IN: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("market_english.json")).expect("built-in plugin translations are valid"));
// Leaked so names can be borrowed freely; it only grows when the user asks for a translation.
static SAVED: RwLock<BTreeMap<String, &'static str>> = RwLock::new(BTreeMap::new());
static WORK: Mutex<Work> = Mutex::new(Work { running: false, error: None });

#[derive(Clone)]
pub(super) struct Work {
    pub running: bool,
    pub error: Option<String>,
}

fn chinese(text: &str) -> bool {
    text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
}

fn lookup(text: &str) -> Option<&'static str> {
    BUILT_IN.get(text).map(String::as_str)
        .or_else(|| SAVED.read().unwrap_or_else(|e| e.into_inner()).get(text).copied())
}

/// A plugin's name, in English when we have one.
pub(crate) fn english(text: &str) -> &str {
    if crate::locale::is_english() { lookup(text).unwrap_or(text) } else { text }
}

/// Descriptions often end in a link that changes with every version, so the text before it is looked up on its own.
fn translated(text: &str) -> Option<Cow<'static, str>> {
    if let Some(known) = lookup(text) { return Some(known.into()); }
    let (head, link) = text.split_at(text.find("https://")?);
    if chinese(link) { return None; }
    lookup(head.trim_end()).map(|known| format!("{known} {}", link.replace('：', ": ")).into())
}

pub(super) fn description(text: &str) -> Cow<'_, str> {
    if crate::locale::is_english() { translated(text).unwrap_or(text.into()) } else { text.into() }
}

pub(super) fn missing(text: &str) -> bool {
    crate::locale::is_english() && chinese(text) && translated(text).is_none()
}

fn file(dir: &Path) -> PathBuf {
    dir.join("market-english.json")
}

pub(super) fn load(dir: &Path) {
    let Ok(text) = std::fs::read_to_string(file(dir)) else { return; };
    let Ok(known) = serde_json::from_str::<BTreeMap<String, String>>(&text) else { return; };
    let mut saved = SAVED.write().unwrap_or_else(|e| e.into_inner());
    for (from, to) in known { saved.entry(from).or_insert_with(|| to.leak()); }
}

pub(super) fn work() -> Work {
    WORK.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Translates in the background; each answer shows up as soon as it arrives.
pub(super) fn translate(ctx: &eframe::egui::Context, dir: &Path, texts: Vec<String>) {
    {
        let mut work = WORK.lock().unwrap_or_else(|e| e.into_inner());
        if work.running { return; }
        *work = Work { running: true, error: None };
    }
    let (ctx, path) = (ctx.clone(), file(dir));
    std::thread::spawn(move || {
        let result = (|| {
            let agent = crate::updates::http_agent_builder()?.build();
            for text in texts {
                let english = in_pieces(&text, |piece| ask(&agent, piece))?;
                SAVED.write().unwrap_or_else(|e| e.into_inner()).insert(text, english.leak());
                ctx.request_repaint();
            }
            Ok::<_, String>(())
        })();
        // Keep what arrived even if a later one failed.
        let saved = serde_json::to_vec_pretty(&*SAVED.read().unwrap_or_else(|e| e.into_inner())).unwrap_or_default();
        let kept = crate::model::atomic_write(&path, &saved).map_err(|error| error.to_string());
        *WORK.lock().unwrap_or_else(|e| e.into_inner()) = Work { running: false, error: result.and(kept).err() };
        ctx.request_repaint();
    });
}

/// The service takes up to 500 bytes at a time. Splits between sentences and leaves links alone.
fn in_pieces(text: &str, ask: impl Fn(&str) -> Result<String, String>) -> Result<String, String> {
    const LIMIT: usize = 450;
    let mut pieces: Vec<String> = Vec::new();
    for sentence in text.split_inclusive(['。', '；', '！', '？', '\n']) {
        let (words, link) = sentence.split_at(sentence.find("http").unwrap_or(sentence.len()));
        for part in [words, link] {
            let mut rest = part;
            while !rest.is_empty() {
                let mut cut = rest.len().min(LIMIT);
                while !rest.is_char_boundary(cut) { cut -= 1; }
                let (piece, after) = rest.split_at(cut);
                match pieces.last_mut() {
                    Some(last) if chinese(last) && chinese(piece) && last.len() + piece.len() <= LIMIT => last.push_str(piece),
                    _ => pieces.push(piece.into()),
                }
                rest = after;
            }
        }
    }
    let done: Result<Vec<_>, _> = pieces.iter().map(|piece| if chinese(piece) { ask(piece) } else { Ok(piece.clone()) }).collect();
    Ok(done?.iter().map(|piece| piece.trim()).filter(|piece| !piece.is_empty()).collect::<Vec<_>>().join(" "))
}

fn ask(agent: &ureq::Agent, text: &str) -> Result<String, String> {
    use std::io::Read;
    let mut body = String::new();
    agent.get("https://api.mymemory.translated.net/get").query("q", text).query("langpair", "zh-CN|en")
        .set("User-Agent", concat!("Daozai/", env!("CARGO_PKG_VERSION"))).call()
        .map_err(|_| "Couldn't reach the translation service. Check your connection and try again.".to_owned())?
        .into_reader().take(256 * 1024).read_to_string(&mut body).map_err(|error| error.to_string())?;
    answer(&body, text)
}

fn answer(body: &str, asked: &str) -> Result<String, String> {
    let reply: serde_json::Value = serde_json::from_str(body).map_err(|_| "The translation service sent an unreadable answer.".to_owned())?;
    // Errors come back as normal answers, with the message in place of the translation.
    let status = &reply["responseStatus"];
    let status = status.as_u64().or_else(|| status.as_str()?.parse().ok());
    if status == Some(429) || reply["quotaFinished"] == true {
        return Err("The free translation limit for today is used up. Try again tomorrow.".into());
    }
    let text = reply["responseData"]["translatedText"].as_str().unwrap_or_default();
    let text: String = text.replace("&quot;", "\"").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
        .chars().filter(|c| !c.is_control()).take(asked.chars().count() * 8 + 80).collect();
    if status != Some(200) || text.trim().is_empty() || text == asked {
        return Err("The translation service had no answer for this plugin.".into());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_plugins_are_shown_in_english_even_when_only_their_link_changed() {
        let name = "冲泡计时";
        let guide = BUILT_IN.iter().find(|(_, english)| english.ends_with("Setup guide:")).unwrap();
        let new_version = format!("{} https://github.com/someone/new-version/README.md", guide.0);
        assert_eq!((english(name), &*description(&new_version), missing(name)), (name, &*new_version, false), "Chinese mode changes nothing");
        crate::locale::set(crate::locale::Language::English);
        let shown = (english(name), description(&new_version), missing(&new_version), missing("还没翻译的插件"), missing("Token"));
        crate::locale::set(crate::locale::Language::Chinese);
        assert_eq!(shown, ("Brew Timer", format!("{} https://github.com/someone/new-version/README.md", guide.1).into(), false, true, false));
        assert!(BUILT_IN.iter().all(|(from, to)| chinese(from) && !to.trim().is_empty()));
    }

    #[test]
    fn long_texts_are_split_between_sentences_and_links_are_kept() {
        let sentence = "在岛上查看任务进度和用量，需要先运行桥接程序。";
        let text = format!("{}安装说明：https://example.com/a/中.md", sentence.repeat(20));
        let asked = std::cell::RefCell::new(Vec::new());
        let result = in_pieces(&text, |piece| { asked.borrow_mut().push(piece.to_owned()); Ok("ok.".into()) }).unwrap();
        assert!(asked.borrow().iter().all(|piece| piece.len() <= 450 && !piece.is_empty()), "{:?}", asked.borrow());
        assert!(asked.borrow().len() < 8, "short sentences share a request");
        assert!(asked.borrow().iter().filter(|piece| !piece.contains("http")).all(|piece| piece.ends_with(['。', '：'])));
        assert!(result.starts_with("ok. ok."));
        assert_eq!(in_pieces("看文档 https://example.com/a", |_| Ok("See the docs".into())).unwrap(), "See the docs https://example.com/a");
        assert!(in_pieces("失败", |_| Err("no".into())).is_err());
    }

    #[test]
    #[ignore = "asks the real translation service"]
    fn live_translation() {
        let agent = crate::updates::http_agent_builder().unwrap().build();
        let english = in_pieces("泡茶或咖啡时逐泡计时，在岛上查看当前用时和最近四泡记录。安装说明 https://example.com/a", |piece| ask(&agent, piece)).unwrap();
        println!("{english}");
        assert!(english.contains("tea") && english.ends_with("https://example.com/a"));
    }

    #[test]
    fn service_answers_are_checked_before_use() {
        let body = |text: &str, status: &str| format!(r#"{{"responseData":{{"translatedText":"{text}"}},"quotaFinished":false,"responseStatus":{status}}}"#);
        assert_eq!(answer(&body("Tom&#39;s &quot;Timer&quot;\\u0007", "200"), "计时").unwrap(), "Tom's \"Timer\"");
        assert!(answer(&body("MYMEMORY WARNING: YOU USED ALL AVAILABLE FREE TRANSLATIONS", "\"429\""), "计时").unwrap_err().contains("tomorrow"));
        assert!(answer(&body("QUERY LENGTH LIMIT EXCEEDED", "403"), "计时").is_err());
        assert!(answer(&body("", "200"), "计时").is_err());
        assert!(answer(&body("计时", "200"), "计时").is_err());
        assert!(answer("<html>", "计时").is_err());
        assert!(answer(&body(&"x".repeat(9000), "200"), "计时").unwrap().len() < 200);
    }
}
