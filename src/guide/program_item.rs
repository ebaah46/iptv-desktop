use chrono::{DateTime, Duration, Local, NaiveDate, Utc};
use libcore::domain::{Program, Programs};
use qtbridge::QModelItem;
use std::collections::HashMap;

/// A single programme as consumed by the UI layer.
///
/// Timestamps are kept as epoch milliseconds so QML can compare or sort them,
/// while the `*Label` fields are pre-formatted in the local timezone.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgramItem {
    pub title: String,
    pub description: String,
    pub start_ms: i64,
    pub stop_ms: i64,
    pub start_label: String,
    pub stop_label: String,
    pub date_label: String,
    pub is_current: bool,
    pub is_next: bool,
    pub progress: f64,
}

impl ProgramItem {
    fn from_program(program: &Program, today: NaiveDate) -> Self {
        let start_local = program.start.with_timezone(&Local);
        let stop_local = program.stop.with_timezone(&Local);

        Self {
            title: program.title.clone(),
            description: program.description.clone(),
            start_ms: program.start.timestamp_millis(),
            stop_ms: program.stop.timestamp_millis(),
            start_label: start_local.format("%H:%M").to_string(),
            stop_label: stop_local.format("%H:%M").to_string(),
            date_label: date_label(start_local.date_naive(), today),
            is_current: false,
            is_next: false,
            progress: 0.0,
        }
    }

    fn same_broadcast(&self, other: &Self) -> bool {
        self.start_ms == other.start_ms
            && self.stop_ms == other.stop_ms
            && self.title == other.title
    }
}

impl QModelItem for ProgramItem {
    type T0 = String; // title
    type T1 = String; // description
    type T2 = i64; // start_ms
    type T3 = i64; // stop_ms
    type T4 = String; // start_label
    type T5 = String; // stop_label
    type T6 = String; // date_label
    type T7 = bool; // is_current
    type T8 = bool; // is_next
    type T9 = f64; // progress
    type T10 = ();
    type T11 = ();
    type T12 = ();
    type T13 = ();
    type T14 = ();

    fn get0(&self) -> Option<&Self::T0> {
        Some(&self.title)
    }
    fn get1(&self) -> Option<&Self::T1> {
        Some(&self.description)
    }
    fn get2(&self) -> Option<&Self::T2> {
        Some(&self.start_ms)
    }
    fn get3(&self) -> Option<&Self::T3> {
        Some(&self.stop_ms)
    }
    fn get4(&self) -> Option<&Self::T4> {
        Some(&self.start_label)
    }
    fn get5(&self) -> Option<&Self::T5> {
        Some(&self.stop_label)
    }
    fn get6(&self) -> Option<&Self::T6> {
        Some(&self.date_label)
    }
    fn get7(&self) -> Option<&Self::T7> {
        Some(&self.is_current)
    }
    fn get8(&self) -> Option<&Self::T8> {
        Some(&self.is_next)
    }
    fn get9(&self) -> Option<&Self::T9> {
        Some(&self.progress)
    }

    fn role_names() -> HashMap<i32, String> {
        let mut map = HashMap::new();
        map.insert(0, "title".to_string());
        map.insert(1, "description".to_string());
        map.insert(2, "startMs".to_string());
        map.insert(3, "stopMs".to_string());
        map.insert(4, "startLabel".to_string());
        map.insert(5, "stopLabel".to_string());
        map.insert(6, "dateLabel".to_string());
        map.insert(7, "isCurrent".to_string());
        map.insert(8, "isNext".to_string());
        map.insert(9, "progress".to_string());
        map
    }
}

/// Normalises the core's programme list for display.
///
/// Sorts by start time, drops identical broadcasts merged from multiple feeds,
/// and marks the current/next programme relative to `now`. Returns the items
/// along with the current and next indices (`-1` when absent).
pub fn build_items(programs: Programs, now: DateTime<Utc>) -> (Vec<ProgramItem>, i32, i32) {
    let mut programs = programs;
    programs.sort_by_key(|program| program.start);

    let today = now.with_timezone(&Local).date_naive();
    let mut items: Vec<ProgramItem> = Vec::with_capacity(programs.len());
    for program in programs {
        let item = ProgramItem::from_program(&program, today);
        if items
            .last()
            .is_some_and(|previous| previous.same_broadcast(&item))
        {
            continue;
        }
        items.push(item);
    }

    let (current_index, next_index) = refresh_items(&mut items, now.timestamp_millis());
    (items, current_index, next_index)
}

/// Recomputes `is_current`, `is_next`, and `progress` in place using `now_ms`.
/// Returns the current and next item indices (`-1` when absent).
pub fn refresh_items(items: &mut [ProgramItem], now_ms: i64) -> (i32, i32) {
    let current_index = items
        .iter()
        .position(|item| item.start_ms <= now_ms && now_ms < item.stop_ms);
    let next_index = items.iter().position(|item| item.start_ms > now_ms);

    for (index, item) in items.iter_mut().enumerate() {
        item.is_current = Some(index) == current_index;
        item.is_next = Some(index) == next_index;
        item.progress = 0.0;
    }

    if let Some(index) = current_index {
        let item = &mut items[index];
        let duration = item.stop_ms - item.start_ms;
        if duration > 0 {
            let elapsed = (now_ms - item.start_ms).clamp(0, duration);
            item.progress = elapsed as f64 / duration as f64;
        }
    }

    (
        current_index.map_or(-1, |index| index as i32),
        next_index.map_or(-1, |index| index as i32),
    )
}

fn date_label(date: NaiveDate, today: NaiveDate) -> String {
    if date == today {
        "Today".to_string()
    } else if date == today + Duration::days(1) {
        "Tomorrow".to_string()
    } else {
        date.format("%a %d %b").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;
    use std::sync::Arc;

    fn utc(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .unwrap()
            .with_timezone(&Utc)
    }

    fn program(channel: &str, title: &str, start: &str, stop: &str) -> Arc<Program> {
        Arc::new(Program {
            channel_id: channel.to_string(),
            title: title.to_string(),
            description: format!("{title} description"),
            start: utc(start),
            stop: utc(stop),
        })
    }

    #[test]
    fn sorts_and_marks_current_and_next() {
        let now = utc("2026-12-15T12:30:00Z");
        let programs = vec![
            program(
                "c@SD",
                "Next",
                "2026-12-15T13:00:00Z",
                "2026-12-15T14:00:00Z",
            ),
            program(
                "c@SD",
                "Past",
                "2026-12-15T10:00:00Z",
                "2026-12-15T11:00:00Z",
            ),
            program(
                "c@SD",
                "Current",
                "2026-12-15T12:00:00Z",
                "2026-12-15T13:00:00Z",
            ),
        ];

        let (items, current_index, next_index) = build_items(programs, now);

        let titles: Vec<&str> = items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, vec!["Past", "Current", "Next"]);
        assert_eq!(current_index, 1);
        assert_eq!(next_index, 2);
        assert!(items[1].is_current);
        assert!(items[2].is_next);
        assert!(!items[0].is_current);
        assert!((items[1].progress - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn dedupes_identical_broadcasts_from_multiple_feeds() {
        let now = utc("2026-12-15T12:30:00Z");
        let programs = vec![
            program(
                "c@SD",
                "Same",
                "2026-12-15T12:00:00Z",
                "2026-12-15T13:00:00Z",
            ),
            program(
                "c@HD",
                "Same",
                "2026-12-15T12:00:00Z",
                "2026-12-15T13:00:00Z",
            ),
            program(
                "c@SD",
                "Other",
                "2026-12-15T13:00:00Z",
                "2026-12-15T14:00:00Z",
            ),
        ];

        let (items, _, _) = build_items(programs, now);

        let titles: Vec<&str> = items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, vec!["Same", "Other"]);
    }

    #[test]
    fn no_current_programme_uses_first_future_as_next() {
        let now = utc("2026-12-15T11:30:00Z");
        let programs = vec![program(
            "c@SD",
            "Later",
            "2026-12-15T12:00:00Z",
            "2026-12-15T13:00:00Z",
        )];

        let (items, current_index, next_index) = build_items(programs, now);

        assert_eq!(current_index, -1);
        assert_eq!(next_index, 0);
        assert!(items[0].is_next);
        assert_eq!(items[0].progress, 0.0);
    }

    #[test]
    fn labels_use_local_timezone() {
        let start = utc("2026-12-15T12:00:00Z");
        let now = start + chrono::Duration::minutes(30);
        let programs = vec![program(
            "c@SD",
            "Show",
            "2026-12-15T12:00:00Z",
            "2026-12-15T13:00:00Z",
        )];

        let (items, _, _) = build_items(programs, now);

        let expected_start = start.with_timezone(&Local).format("%H:%M").to_string();
        let expected_stop = utc("2026-12-15T13:00:00Z")
            .with_timezone(&Local)
            .format("%H:%M")
            .to_string();
        assert_eq!(items[0].start_label, expected_start);
        assert_eq!(items[0].stop_label, expected_stop);
        assert_eq!(items[0].date_label, "Today");
    }

    #[test]
    fn refresh_items_moves_current_marker() {
        let now = utc("2026-12-15T12:30:00Z");
        let programs = vec![
            program(
                "c@SD",
                "One",
                "2026-12-15T12:00:00Z",
                "2026-12-15T13:00:00Z",
            ),
            program(
                "c@SD",
                "Two",
                "2026-12-15T13:00:00Z",
                "2026-12-15T14:00:00Z",
            ),
        ];
        let (mut items, _, _) = build_items(programs, now);

        let (current_index, next_index) =
            refresh_items(&mut items, utc("2026-12-15T13:15:00Z").timestamp_millis());

        assert_eq!(current_index, 1);
        assert_eq!(next_index, -1);
        assert!(!items[0].is_current);
        assert!(items[1].is_current);
        assert!((items[1].progress - 0.25).abs() < f64::EPSILON);
    }
}
