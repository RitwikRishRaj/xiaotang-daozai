use super::*;

// English-only fork: every island page and settings tab must draw no Chinese text.
fn chinese(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3000}'..='\u{303f}' | '\u{ff00}'..='\u{ffef}'))
}

fn chinese_texts(shapes: &[egui::epaint::ClippedShape], place: &str, found: &mut Vec<String>) {
    for shape in shapes {
        if let egui::Shape::Text(t) = &shape.shape {
            // "简体中文" is the language picker, which only exists in test builds.
            // "10月28日 周三" is the test harness's fixed date; the app formats the real date in English (main.rs local_now).
            if chinese(&t.galley.text().replace('＋', "")) && !matches!(t.galley.text(), "简体中文" | "10月28日 周三") {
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
    let mut found = Vec::new();

    // Weather labels are stored in Chinese and translated for display, so feed a forecast that includes "明天".
    h.app.weather.snapshot = Some(crate::weather::Snapshot {
        place: "Bhubaneswar".into(), temp: 25.0,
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
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(600.0, 450.0))),
            viewports: std::iter::once((id, egui::ViewportInfo::default())).collect(),
            ..Default::default()
        };
        *capture.lock().unwrap() = Some(ctx.run(raw, |ctx| (viewport.viewport_ui_cb)(ctx)));
    });
    for tab in (0..17).chain([crate::extras::SETTINGS_TAB_TIME_ISLAND]) {
        h.app.settings_tab = tab;
        for _ in 0..3 {let _ = h.ctx.run(Default::default(), |ctx| h.app.settings_ui(ctx, false));}
        if let Some(frame) = output.lock().unwrap().take() {
            chinese_texts(&frame.shapes, &format!("settings tab {tab} ({})", crate::extras::settings_tab_group_for_tests(tab)), &mut found);
        }
    }

    crate::locale::set(crate::locale::Language::Chinese);
    assert!(found.is_empty(), "Chinese text in the English UI ({}):\n{}", found.len(), found.join("\n"));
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
#[ignore = "exports the English island pages for a visual check; set DAOZAI_FEATURE_PREVIEW_DIR"]
fn english_pages_gallery() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dest = std::path::PathBuf::from(std::env::var_os("DAOZAI_FEATURE_PREVIEW_DIR").unwrap());
    std::fs::create_dir_all(&dest).unwrap();
    let mut h = H::new();
    crate::locale::set(crate::locale::Language::English);
    let mut raster = feature_raster();
    h.app.todos.items.push(crate::model::TodoItem {text: "Dinner with friends".into(), due: Some("2026-11-04 18:30".into()), ..Default::default()});
    for page in 0..crate::app::PAGE_NAMES.len() {
        if page == crate::app::OFFICE_PAGE {continue;}
        h.app.set_page_visible(page, true);
        h.app.show_page(page);
        shoot_feature(&mut h, &mut raster, &dest, &format!("en-page-{page:02}"), 60, Some(H::local(180.0, 80.0)), "2026-11-04");
    }
    crate::locale::set(crate::locale::Language::Chinese);
}
