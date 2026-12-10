//! History Domain Store: Manages recorded API request/response history,
//! favorites, filtering, and chronological grouping.

use aura_core::model::{HistoryEntry, HttpMethod};
use chrono::{DateTime, Local, Utc};

/// Maximum number of non-favorite history entries retained automatically.
pub const MAX_HISTORY_ENTRIES: usize = 500;

/// Status class filter for history entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HistoryStatusFilter {
    #[default]
    All,
    Success2xx,
    Errors,
}

impl HistoryStatusFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All Status",
            Self::Success2xx => "2xx",
            Self::Errors => "4xx / 5xx / Err",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::All => Self::Success2xx,
            Self::Success2xx => Self::Errors,
            Self::Errors => Self::All,
        }
    }
}

/// Chronological bucket for grouping history entries in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryDateBucket {
    Today,
    Yesterday,
    Last7Days,
    Older,
}

impl HistoryDateBucket {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::Last7Days => "Last 7 Days",
            Self::Older => "Older",
        }
    }
}

/// Observable store for request/response history.
#[derive(Debug, Clone, Default)]
pub struct HistoryStore {
    pub entries: Vec<HistoryEntry>,
    pub search_query: String,
    pub favorites_only: bool,
    pub method_filter: Option<HttpMethod>,
    pub status_filter: HistoryStatusFilter,
    pub loaded: bool,
}

impl HistoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces all entries (e.g. after async load), keeping newest-first order.
    pub fn replace_all(&mut self, mut entries: Vec<HistoryEntry>) {
        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        self.entries = entries;
        self.enforce_cap();
        self.loaded = true;
    }

    /// Records a new execution at the top of history and enforces the retention cap.
    pub fn record(&mut self, entry: HistoryEntry) {
        self.entries.insert(0, entry);
        self.enforce_cap();
    }

    /// Evicts oldest non-favorite entries when total entries exceed `MAX_HISTORY_ENTRIES`.
    fn enforce_cap(&mut self) {
        if self.entries.len() <= MAX_HISTORY_ENTRIES {
            return;
        }
        let mut excess = self.entries.len() - MAX_HISTORY_ENTRIES;
        let mut idx = self.entries.len();
        while excess > 0 && idx > 0 {
            idx -= 1;
            if !self.entries[idx].is_favorite {
                self.entries.remove(idx);
                excess -= 1;
            }
        }
    }

    /// Toggles the favorite flag on an entry by ID. Returns the new favorite state.
    pub fn toggle_favorite(&mut self, id: &str) -> Option<bool> {
        let entry = self.entries.iter_mut().find(|e| e.id == id)?;
        entry.is_favorite = !entry.is_favorite;
        Some(entry.is_favorite)
    }

    /// Deletes a single entry by ID. Returns `true` if removed.
    pub fn delete_entry(&mut self, id: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.entries.len() < before
    }

    /// Clears all non-favorite entries, preserving favorites. Returns count removed.
    pub fn clear_non_favorites(&mut self) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| e.is_favorite);
        before - self.entries.len()
    }

    /// Cycles the HTTP method filter (`None -> GET -> POST -> PUT -> PATCH -> DELETE -> None`).
    pub fn cycle_method_filter(&mut self) {
        self.method_filter = match self.method_filter {
            None => Some(HttpMethod::GET),
            Some(HttpMethod::GET) => Some(HttpMethod::POST),
            Some(HttpMethod::POST) => Some(HttpMethod::PUT),
            Some(HttpMethod::PUT) => Some(HttpMethod::PATCH),
            Some(HttpMethod::PATCH) => Some(HttpMethod::DELETE),
            Some(_) => None,
        };
    }

    /// Finds an entry by ID.
    pub fn find(&self, id: &str) -> Option<&HistoryEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Returns entries matching the current search and filter criteria.
    pub fn filtered_entries(&self) -> Vec<&HistoryEntry> {
        let query = self.search_query.trim().to_ascii_lowercase();
        self.entries
            .iter()
            .filter(|entry| {
                if self.favorites_only && !entry.is_favorite {
                    return false;
                }
                if let Some(method) = self.method_filter {
                    if entry.request.method != method {
                        return false;
                    }
                }
                match self.status_filter {
                    HistoryStatusFilter::All => {}
                    HistoryStatusFilter::Success2xx => {
                        let ok = entry
                            .status_code()
                            .is_some_and(|s| (200..300).contains(&s));
                        if !ok {
                            return false;
                        }
                    }
                    HistoryStatusFilter::Errors => {
                        let is_err = entry.error.is_some()
                            || entry.status_code().is_some_and(|s| s >= 400);
                        if !is_err {
                            return false;
                        }
                    }
                }
                if !query.is_empty() {
                    let url_match = entry.display_url().to_ascii_lowercase().contains(&query)
                        || entry.request.url.to_ascii_lowercase().contains(&query);
                    let name_match = entry.request.name.to_ascii_lowercase().contains(&query);
                    let method_match = entry
                        .request
                        .method
                        .as_str()
                        .to_ascii_lowercase()
                        .contains(&query);
                    let status_match = entry
                        .status_code()
                        .is_some_and(|s| s.to_string().contains(&query));
                    let err_match = entry
                        .error
                        .as_ref()
                        .is_some_and(|e| e.to_ascii_lowercase().contains(&query));
                    if !(url_match || name_match || method_match || status_match || err_match) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    /// Groups filtered entries into chronological date buckets.
    pub fn grouped_entries(&self, now: DateTime<Utc>) -> Vec<(HistoryDateBucket, Vec<&HistoryEntry>)> {
        let today = now.with_timezone(&Local).date_naive();
        let mut buckets: [Vec<&HistoryEntry>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

        for entry in self.filtered_entries() {
            let entry_date = entry.timestamp.with_timezone(&Local).date_naive();
            let days_ago = (today - entry_date).num_days();
            let idx = if days_ago <= 0 {
                0
            } else if days_ago == 1 {
                1
            } else if days_ago < 7 {
                2
            } else {
                3
            };
            buckets[idx].push(entry);
        }

        let kinds = [
            HistoryDateBucket::Today,
            HistoryDateBucket::Yesterday,
            HistoryDateBucket::Last7Days,
            HistoryDateBucket::Older,
        ];
        kinds
            .into_iter()
            .zip(buckets)
            .filter(|(_, items)| !items.is_empty())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aura_core::model::{AuraRequest, AuraResponse};
    use chrono::Duration;

    fn make_entry(method: HttpMethod, url: &str, status: u16, fav: bool) -> HistoryEntry {
        let req = AuraRequest::new("Test", method, url);
        let resp = AuraResponse {
            status,
            status_text: "OK".to_string(),
            duration_ms: 10,
            size_bytes: 0,
            headers: std::collections::HashMap::new(),
            body: String::new(),
            timestamp: Utc::now(),
            assertions: Vec::new(),
            console_logs: Vec::new(),
            script_errors: Vec::new(),
            sse_events: Vec::new(),
            stream_messages: Vec::new(),
            timing: None,
            captured_cookies: Vec::new(),
            next_request: None,
            stop_chain: false,
            exported_variables: std::collections::HashMap::new(),
        };
        let mut entry =
            HistoryEntry::from_execution(req, url.to_string(), None, None, resp);
        entry.is_favorite = fav;
        entry
    }

    #[test]
    fn cap_evicts_oldest_non_favorites_and_keeps_favorites() {
        let mut store = HistoryStore::new();
        let mut fav_old = make_entry(HttpMethod::GET, "https://fav.example.com", 200, true);
        fav_old.id = "fav-1".to_string();
        store.record(fav_old);

        for i in 0..MAX_HISTORY_ENTRIES {
            let mut e = make_entry(HttpMethod::GET, &format!("https://api.test/{i}"), 200, false);
            e.id = format!("nonfav-{i}");
            store.record(e);
        }

        assert_eq!(store.entries.len(), MAX_HISTORY_ENTRIES);
        assert!(store.find("fav-1").is_some(), "favorite must not be evicted");
        assert!(
            store.find("nonfav-0").is_none(),
            "oldest non-favorite should be evicted"
        );
    }

    #[test]
    fn clear_non_favorites_retains_starred_entries() {
        let mut store = HistoryStore::new();
        store.record(make_entry(HttpMethod::GET, "https://a.com", 200, true));
        store.record(make_entry(HttpMethod::POST, "https://b.com", 201, false));
        let removed = store.clear_non_favorites();
        assert_eq!(removed, 1);
        assert_eq!(store.entries.len(), 1);
        assert!(store.entries[0].is_favorite);
    }

    #[test]
    fn filters_by_search_method_status_and_favorites() {
        let mut store = HistoryStore::new();
        store.record(make_entry(HttpMethod::GET, "https://api.test/users", 200, true));
        store.record(make_entry(HttpMethod::POST, "https://api.test/orders", 500, false));

        store.search_query = "users".to_string();
        assert_eq!(store.filtered_entries().len(), 1);

        store.search_query.clear();
        store.method_filter = Some(HttpMethod::POST);
        assert_eq!(store.filtered_entries().len(), 1);

        store.method_filter = None;
        store.status_filter = HistoryStatusFilter::Errors;
        assert_eq!(store.filtered_entries().len(), 1);

        store.status_filter = HistoryStatusFilter::All;
        store.favorites_only = true;
        assert_eq!(store.filtered_entries().len(), 1);
    }

    #[test]
    fn groups_entries_by_date_buckets() {
        let mut store = HistoryStore::new();
        let now = Utc::now();
        let mut e_today = make_entry(HttpMethod::GET, "https://today", 200, false);
        e_today.timestamp = now;
        let mut e_yesterday = make_entry(HttpMethod::GET, "https://yesterday", 200, false);
        e_yesterday.timestamp = now - Duration::days(1);
        let mut e_week = make_entry(HttpMethod::GET, "https://week", 200, false);
        e_week.timestamp = now - Duration::days(3);
        let mut e_old = make_entry(HttpMethod::GET, "https://old", 200, false);
        e_old.timestamp = now - Duration::days(14);

        store.replace_all(vec![e_old, e_week, e_yesterday, e_today]);
        let groups = store.grouped_entries(now);
        assert_eq!(groups.len(), 4);
        assert_eq!(groups[0].0, HistoryDateBucket::Today);
        assert_eq!(groups[1].0, HistoryDateBucket::Yesterday);
        assert_eq!(groups[2].0, HistoryDateBucket::Last7Days);
        assert_eq!(groups[3].0, HistoryDateBucket::Older);
    }
}
