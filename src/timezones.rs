//! 中文城市时区表和按城市搜索的时区选择列表，岛仔设置和插件设置共用。

use eframe::egui;
use std::sync::OnceLock;

pub(crate) struct TimezoneCity {
    pub city: &'static str,
    pub region: &'static str,
    pub zone: &'static str,
}

pub(crate) fn timezone_cities(query: &str) -> impl Iterator<Item = &'static TimezoneCity> {
    static CITIES: [OnceLock<Vec<TimezoneCity>>; 2] = [const { OnceLock::new() }; 2];
    let english = crate::locale::is_english();
    let entries = CITIES[usize::from(english)].get_or_init(|| {
        if english { include_str!("plugin_timezone_cities_en.tsv") } else { include_str!("plugin_timezone_cities.tsv") }
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| {
                let mut columns = line.split('\t');
                Some(TimezoneCity {
                    city: columns.next()?,
                    region: columns.next()?,
                    zone: columns.next()?,
                })
            })
            .collect()
    });
    let plain = |text: &str| text.to_lowercase().replace('_', " ");
    let query = plain(query.trim());
    entries.iter().filter(move |city| {
        [city.city, city.region, city.zone].iter().any(|text| plain(text).contains(&query))
    })
}

/// 时区代码对应的代表城市，例如 `Europe/London` 对应「伦敦」。
pub(crate) fn timezone_name(zone: &str) -> Option<&'static str> {
    timezone_cities("").find(|city| city.zone.eq_ignore_ascii_case(zone)).map(|city| city.city)
}

/// 下拉框里的搜索框和城市列表。选中城市时返回它，`selected` 是当前选中的时区代码。
pub(crate) fn timezone_search(ui: &mut egui::Ui, id: egui::Id, selected: &str) -> Option<&'static TimezoneCity> {
    let initial = ui.data(|data| data.get_temp::<String>(id));
    let first = initial.is_none();
    let mut query = initial.unwrap_or_default();
    let screen = ui.ctx().screen_rect();
    let search = ui.add(egui::TextEdit::singleline(&mut query)
        .hint_text(crate::tr!("搜索城市、国家或时区", "Search city, country or time zone"))
        .desired_width((screen.width() - 24.0).clamp(245.0, 350.0)));
    if first { search.request_focus(); }
    if first || search.changed() {
        ui.data_mut(|data| data.insert_temp(id, query.clone()));
    }
    let matches: Vec<_> = timezone_cities(&query).collect();
    if matches.is_empty() { ui.weak(crate::tr!("没有符合条件的时区", "No matching time zone")); }
    let row_height = ui.spacing().interact_size.y
        .max(ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().button_padding.y * 2.0);
    let mut choice = None;
    egui::ScrollArea::vertical().id_salt(id).max_height((screen.height() * 0.62).clamp(202.0, 420.0))
        .show_rows(ui, row_height, matches.len(), |ui, rows| {
            for &city in &matches[rows] {
                let label = format!("{} · {} · {}", city.city, city.region, city.zone);
                if ui.add(egui::Button::new(&label).selected(selected == city.zone).frame(false).truncate())
                    .on_hover_text(label).clicked() {
                    choice = Some(city);
                }
            }
        });
    if choice.is_some() { ui.data_mut(|data| data.remove::<String>(id)); }
    choice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_time_zones_are_in_english_and_found_in_any_case() {
        let chinese: std::collections::HashSet<_> = timezone_cities("").map(|city| city.zone).collect();
        crate::locale::set(crate::locale::Language::English);
        let cities: Vec<_> = timezone_cities("").collect();
        let zone = |query: &str| timezone_cities(query).next().map(|city| city.zone);
        let found = [zone("delhi"), zone("LONDON"), zone("sao paulo"), zone("new york"), zone("america/new_york"), zone("nowhere")];
        let name = timezone_name("Asia/Shanghai");
        crate::locale::set(crate::locale::Language::Chinese);
        assert!(cities.iter().all(|city| !city.region.is_empty() && !format!("{}{}", city.city, city.region).chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))));
        assert_eq!(cities.iter().map(|city| city.zone).collect::<std::collections::HashSet<_>>(), chinese);
        assert_eq!(cities.len(), chinese.len(), "one row per zone, so the picked row is the one shown afterwards");
        assert_eq!(found, [Some("Asia/Kolkata"), Some("Europe/London"), Some("America/Sao_Paulo"), Some("America/New_York"), Some("America/New_York"), None]);
        assert_eq!(name, Some("Beijing, Shanghai"));
    }
}
