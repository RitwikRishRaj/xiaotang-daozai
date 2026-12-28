use super::*;

// English-only fork: every island page and settings tab must draw no Chinese text.
fn chinese(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3000}'..='\u{303f}' | '\u{ff00}'..='\u{ffef}'))
}

fn chinese_texts(shapes: &[egui::epaint::ClippedShape], place: &str, found: &mut Vec<String>) {
    for shape in shapes {
        if let egui::Shape::Text(t) = &shape.shape {
            // "简体中文" is the language picker, which only exists in test builds.
            // "服务主机" (Service Host) comes from the sampling thread, which stays Chinese in tests only; the list may clip it.
            // "10月28日 周三" is the test harness's fixed date; the app formats the real date in English (main.rs local_now).
            if chinese(&t.galley.text().replace('＋', "")) && !matches!(t.galley.text(), "简体中文" | "10月28日 周三") && !"服务主机".starts_with(t.galley.text().trim_end_matches('…')) {
                let line = format!("{place}: {:?}", t.galley.text());
                if !found.contains(&line) {found.push(line);}
            }
        }
    }
}

#[test]
fn english_ui_draws_no_chinese() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut h = H::new();
    crate::locale::set(crate::locale::Language::English); // after H::new, which applies the saved (Chinese) setting
    h.app.listener_status = "Not connected".into(); // filled in while H::new was still Chinese
    let mut found = Vec::new();

    // Weather labels are stored in Chinese and translated for display, so feed a forecast that includes "明天".
    h.app.weather.snapshot = Some(crate::weather::Snapshot {
        place: "Sydney".into(), temp: 25.0,
        days: [("今天", "2026-11-29"), ("明天", "2026-11-30"), ("周二", "2026-12-01"), ("周三", "2026-12-02"), ("周四", "2026-12-03"), ("周五", "2026-12-04"), ("周六", "2026-12-05")]
            .into_iter().map(|(label, date)| crate::weather::Day {label: label.into(), date: date.into(), high: 28.0, low: 20.0, ..Default::default()}).collect(),
        at: chrono::Utc::now().timestamp(), ..Default::default()
    });
    for page in 0..crate::app::PAGE_NAMES.len() {
        h.app.set_page_visible(page, true);
        h.app.show_page(page);
        h.hover(H::local(250.0, 65.0), 1.0);
        let texts = h.shapes.iter().filter(|s| matches!(s.shape, egui::Shape::Text(_))).count();
        assert!(texts > 1, "island page {page} did not open");
        chinese_texts(&h.shapes, &format!("island page {page} ({})", crate::app::PAGE_NAMES[page]), &mut found);
        assert!(!h.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().starts_with("Lunar"))), "page {page} shows a lunar date");
    }
    h.hover(Pos2::new(900.0, 600.0), 1.0);
    chinese_texts(&h.shapes, "collapsed island", &mut found);

    h.app.open_settings();
    h.ctx.set_embed_viewports(false);
    let output = std::sync::Arc::new(Mutex::new(None));
    let capture = output.clone();
    egui::Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
        let id = viewport.ids.this;
        let raw = egui::RawInput {
            viewport_id: id,
            // Tall enough to draw a whole page: text below the fold is never painted.
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(600.0, 6000.0))),
            viewports: std::iter::once((id, egui::ViewportInfo::default())).collect(),
            ..Default::default()
        };
        *capture.lock().unwrap() = Some(ctx.run(raw, |ctx| (viewport.viewport_ui_cb)(ctx)));
    });
    // The second round opens every menu, tooltip and collapsed section, and the plugin guide.
    let mut opened = std::collections::HashSet::new();
    for everything in [false, true] {
        h.ctx.memory_mut(|memory| memory.set_everything_is_visible(everything));
        if everything {h.ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new("plugin-guide").with("opened"), 0.0_f64);
            data.insert_temp(egui::Id::new("plugin-developer-tools"), true);
        });}
        for tab in (0..=crate::extras::SETTINGS_TAB_PLUGINS).chain([crate::extras::SETTINGS_TAB_TIME_ISLAND]) {
            h.app.settings_tab = tab;
            for _ in 0..3 {let _ = h.ctx.run(Default::default(), |ctx| h.app.settings_ui(ctx, false));}
            if let Some(frame) = output.lock().unwrap().take() {
                opened.extend(frame.shapes.iter().filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(t) if everything => Some(t.galley.text().to_owned()), _ => None,
                }));
                chinese_texts(&frame.shapes, &format!("settings tab {tab} ({}), everything open: {everything}", crate::extras::settings_tab_group_for_tests(tab)), &mut found);
            }
        }
    }
    h.ctx.memory_mut(|memory| memory.set_everything_is_visible(false));
    for text in ["Make a Daozai plugin", "Decide what to show", "Create from template", "CPU temperature and power", "Abidjan · Côte d’Ivoire · Africa/Abidjan"] {
        assert!(opened.contains(text), "the test no longer opens {text:?}");
    }

    crate::locale::set(crate::locale::Language::Chinese);
    assert!(found.is_empty(), "Chinese text in the English UI ({}):\n{}", found.len(), found.join("\n"));
}

#[test]
fn twelve_hour_clock_reaches_every_island_page() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut h = H::new();
    crate::locale::set(crate::locale::Language::English);
    let now = chrono::Local::now();
    let at = |days: i64, hour: u32| (now.date_naive() + chrono::Duration::days(days)).and_hms_opt(hour, 30, 0).unwrap();
    let stamp = |time: chrono::NaiveDateTime| time.and_local_timezone(chrono::Local).unwrap().timestamp();
    h.app.todos.items = vec![crate::model::TodoItem {due: Some(at(1, 18).format("%Y-%m-%d %H:%M").to_string()), ..crate::model::TodoItem::new("Call Sam")}];
    h.app.clipboard.lock().push("Hello", "16:45");
    h.app.weather.snapshot = Some(crate::weather::Snapshot {
        place: "Sydney".into(), temp: 25.0, sunrise: Some("05:41".into()), sunset: Some("20:06".into()), at: now.timestamp(),
        days: vec![crate::weather::Day {label: "今天".into(), date: now.format("%Y-%m-%d").to_string(), ..Default::default()}], ..Default::default()
    });
    h.app.calendar.local = vec![crate::local_calendar::Entry {event: crate::mail::Meeting {
        title: "Design review".into(), start: stamp(at(0, 23)), end: Some(stamp(at(0, 23)) + 900), at: at(0, 23).format("%m-%d %H:%M").to_string(), uid: "review".into(), all_day: false, join: None
    }, reminder: None}];
    h.app.settings.clock_12h = true;
    // Any 24-hour time after noon, or a leading zero, is a page that ignores the setting. Durations such as 25:00 are fine.
    let wrong = regex::Regex::new(r"(^|[^\d:])(0\d|1[3-9]|2[0-3]):[0-5]\d($|[^\d:])|\b\d\dh\b").unwrap();
    let mut found = Vec::new();
    let mut converted = 0;
    for page in 0..crate::app::PAGE_NAMES.len() {
        h.app.set_page_visible(page, true);
        h.app.show_page(page);
        h.hover(H::local(250.0, 65.0), 1.0);
        for shape in &h.shapes {
            let egui::Shape::Text(text) = &shape.shape else {continue;};
            let text = text.galley.text();
            converted += usize::from(text.contains(" AM") || text.contains(" PM"));
            if wrong.is_match(text) {found.push(format!("page {page} ({}): {text:?}", crate::app::PAGE_NAMES[page]));}
        }
    }
    crate::locale::set(crate::locale::Language::Chinese);
    crate::locale::set_twelve_hour(false);
    found.sort(); found.dedup();
    assert!(converted > 5, "only {converted} times were drawn, so this test proves little");
    assert!(found.is_empty(), "24-hour times with the 12-hour clock on:\n{}", found.join("\n"));
}

#[test]
fn english_alert_titles_are_translated() {
    crate::locale::set(crate::locale::Language::English);
    let titles = [crate::office::RECAP_TITLE, crate::office::WRAP_TITLE, crate::office::ENDING_TITLE, "新邮件", "会议提醒", "待办到时间了"]
        .map(crate::app::App::notification_title);
    crate::locale::set(crate::locale::Language::Chinese);
    assert!(titles.iter().all(|title| title.is_ascii()), "{titles:?}");
}

#[test]
fn english_task_repeat_week_starts_on_sunday_and_fits() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut h = H::new();
    crate::locale::set(crate::locale::Language::English);
    h.app.todos.items.push(crate::model::TodoItem {text: "Pay rent".into(), ..Default::default()});
    h.app.open_task_dialog(0);
    h.app.task_dialog.as_mut().unwrap().picker.open = true;
    h.hover(H::local(250.0, 65.0), 1.0);
    let mut chips: Vec<(String, egui::Rect)> = h.shapes.iter().filter_map(|s| match &s.shape {
        egui::Shape::Text(t) if ["S", "M", "T", "W", "Th", "F"].contains(&t.galley.text()) => Some((t.galley.text().to_string(), t.visual_bounding_rect())),
        _ => None,
    }).collect();
    chips.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    assert_eq!(chips.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["S", "M", "T", "W", "Th", "F", "S"]);
    assert!(chips.windows(2).all(|w| w[0].1.right() < w[1].1.left()), "weekday labels overlap: {chips:?}");
    h.click(chips[0].1.center());
    assert_eq!(h.app.task_dialog.as_ref().unwrap().repeat, 1 << 6, "the first chip is Sunday");
    crate::locale::set(crate::locale::Language::Chinese);
}

#[test]
fn long_english_lyrics_wrap_between_words() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut h = H::new();
    let line = "Hold the light a little longer";
    h.media = crate::smtc::NowPlaying {title: "Paper Lanterns".into(), artist: "The Night Ferry".into(), position: 41.0, duration: 214.0, playing: true, ..Default::default()};
    h.app.ly.key = "Paper Lanterns|The Night Ferry|214".into();
    h.app.show_lyrics = true;
    h.app.set_lyrics("Paper Lanterns", "The Night Ferry", 214.0, crate::lyrics::parse_lrc(&format!("[00:36]Drifting\n[00:40]{line}\n[00:46]Till")));
    h.app.show_page(crate::app::MUSIC_PAGE);
    h.hover(H::local(250.0, 65.0), 1.0);
    let rows: Vec<String> = h.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == line && t.galley.rows.len() > 1 => Some(t.galley.rows.iter().map(|row| row.glyphs.iter().map(|g| g.chr).collect()).collect()),
        _ => None,
    }).expect("the active line should need two rows");
    assert_eq!(rows.iter().flat_map(|row| row.split_whitespace()).collect::<Vec<_>>(), line.split_whitespace().collect::<Vec<_>>(), "{rows:?}");
}

#[test]
#[ignore = "exports the English island pages for a visual check; set DAOZAI_FEATURE_PREVIEW_DIR"]
fn english_pages_gallery() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dest = std::path::PathBuf::from(std::env::var_os("DAOZAI_FEATURE_PREVIEW_DIR").unwrap());
    std::fs::create_dir_all(&dest).unwrap();
    let mut h = H::new();
    crate::locale::set(crate::locale::Language::English);
    h.app.settings.clock_12h = std::env::var_os("DAOZAI_PREVIEW_12H").is_some();
    let mut raster = feature_raster();
    use chrono::TimeZone;
    for (text, due) in [("Dinner with friends", Some("2026-11-04 18:30")), ("Renew passport", Some("2026-11-06 10:00")), ("Water the plants", None)] {
        h.app.todos.items.push(crate::model::TodoItem {text: text.into(), due: due.map(str::to_owned), ..Default::default()});
    }
    let start = chrono::Local.with_ymd_and_hms(2026, 11, 4, 9, 0, 0).single().unwrap().timestamp();
    let days = [("今天", "2026-11-04", 29.0, 21.0, 2, 10), ("明天", "2026-11-05", 30.0, 21.0, 1, 5), ("周五", "2026-11-06", 28.0, 20.0, 61, 70), ("周六", "2026-11-07", 27.0, 20.0, 80, 60), ("周日", "2026-11-08", 28.0, 19.0, 3, 20), ("周一", "2026-11-09", 29.0, 19.0, 0, 0), ("周二", "2026-11-10", 29.0, 20.0, 1, 5)];
    h.app.weather.snapshot = Some(crate::weather::Snapshot {
        place: "Sydney".into(), temp: 27.0, feels: Some(29.0), humidity: Some(62), wind: Some(9.0), code: 2, day: true, high: Some(29.0), low: Some(21.0),
        sunrise: Some("05:52".into()), sunset: Some("19:20".into()), at: start + 2400,
        days: days.map(|(label, date, high, low, code, rain)| crate::weather::Day {label: label.into(), date: date.into(), high, low, code, rain}).to_vec(),
        hourly: (0..12).map(|i| crate::weather::Hour {at: start + 3600 * i, hour: 9 + i as u32, code: Some(if i < 7 {2} else {61}), temp: Some(27.0 + (3 - (i - 3).abs()) as f32 * 0.7), rain: Some(if i < 7 {10} else {70}), day: i < 9, ..Default::default()}).collect(),
        ..Default::default()
    });
    // Made-up song and words, so the images carry nobody's lyrics.
    let mut cover = egui::ColorImage::new([96, 96], egui::Color32::BLACK);
    for y in 0..96 {for x in 0..96 {
        let moon = (x as i32 - 66).pow(2) + (y as i32 - 28).pow(2) < 150;
        cover[(x, y)] = if moon {egui::Color32::from_rgb(255, 226, 174)} else if y > 66 + x / 6 {egui::Color32::from_rgb(36, 40, 84)} else {egui::Color32::from_rgb(90 + y as u8, 70 + y as u8 / 2, 150)};
    }}
    h.media = crate::smtc::NowPlaying {title: "Paper Lanterns".into(), artist: "The Night Ferry".into(), position: 41.0, duration: 214.0, playing: true, artwork: Some(std::sync::Arc::new(cover)), ..Default::default()};
    h.app.ly.key = "Paper Lanterns|The Night Ferry|214".into();
    h.app.show_lyrics = true;
    h.app.set_lyrics("Paper Lanterns", "The Night Ferry", 214.0, crate::lyrics::parse_lrc("[00:30]Paper lanterns on the water\n[00:36]Drifting slowly out of town\n[00:40]Hold the light a little longer\n[00:46]Till the evening settles down\n[00:52]We were never good at leaving"));
    for page in 0..crate::app::PAGE_NAMES.len() {
        if page == crate::app::OFFICE_PAGE {continue;}
        h.app.set_page_visible(page, true);
        h.app.show_page(page);
        shoot_feature(&mut h, &mut raster, &dest, &format!("en-page-{page:02}"), 60, Some(H::local(180.0, 80.0)), "2026-11-04");
    }
    let mut view = |h: &mut H, name: &str| shoot_feature(h, &mut raster, &dest, name, 60, Some(H::local(180.0, 80.0)), "2026-11-04");
    h.app.show_page(crate::app::WEATHER_PAGE);
    h.app.weather.hourly_open = true;
    view(&mut h, "en-weather-hourly");
    h.app.weather.solar_open = true;
    view(&mut h, "en-weather-sun");
    h.app.weather.solar_open = false;
    let day = chrono::Local.with_ymd_and_hms(2026, 11, 4, 22, 0, 0).single().unwrap().timestamp();
    h.app.show_page(crate::app::CALENDAR_PAGE);
    h.app.open_calendar_editor_at(day, day + 1800);
    view(&mut h, "en-event-editor");
    h.app.calendar.draft = None;
    h.app.show_page(crate::app::TODO_PAGE);
    h.app.open_task_dialog(0);
    view(&mut h, "en-task-dialog");
    crate::locale::set(crate::locale::Language::Chinese);
}

#[test]
fn every_choice_stays_inside_the_settings_card_when_selected() {
    let ctx = egui::Context::default();
    crate::locale::set(crate::locale::Language::English);
    let skins: Vec<_> = crate::model::Skin::ALL.iter().map(|skin| (*skin, skin.label())).collect();
    for width in [280.0, 330.0, 420.0] {
        for (mut selected, name) in skins.clone() {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let card = egui::UiBuilder::new().max_rect(Rect::from_min_size(ui.min_rect().min, Vec2::new(width, 300.0)));
                    let used = ui.scope_builder(card, |ui| {crate::extras::settings_segmented(ui, &mut selected, &skins, 64.0);}).response.rect.width();
                    assert!(used <= width + 0.5, "{name} selected: {used} wide, only {width} available");
                });
            });
        }
    }
    crate::locale::set(crate::locale::Language::Chinese);
}
