use super::AuraAppState;
use crate::stores::WorkspaceTab;
use chrono::Local;

impl AuraAppState {
    /// Returns the active environment name, if any.
    pub fn active_environment_name(&self) -> Option<String> {
        self.active_environment().map(|e| e.name.clone())
    }

    /// Returns the current workspace display name, if non-empty.
    pub fn current_workspace_name(&self) -> Option<String> {
        let name = self.workspace_store.workspace_name.trim();
        if name.is_empty() {
            None
        } else {
            Some(name.to_string())
        }
    }

    /// Opens a history entry in a workspace tab, pre-populating both its request
    /// and its recorded response. Returns `true` if the entry was found and opened.
    pub fn open_history_entry_in_tab(&mut self, id: &str) -> bool {
        let Some(entry) = self.history_store.find(id).cloned() else {
            return false;
        };

        let status_label = match (&entry.response, &entry.error) {
            (Some(resp), _) => format!("{} {}", resp.status, resp.status_text),
            (None, Some(err)) => format!("Error: {err}"),
            (None, None) => "No response".to_string(),
        };
        let time_label = entry
            .timestamp
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
            .to_string();

        if let Some(idx) = self
            .tabs
            .iter()
            .position(|t| t.request.id == entry.request.id && !t.is_scope_tab())
        {
            self.select_tab(idx);
            if let Some(tab) = self.tabs.get_mut(idx) {
                tab.request = entry.request.clone();
                tab.method = entry.request.method;
                tab.title = entry.request.name.clone();
                tab.response = entry.response.clone();
                tab.sync_spec_from_request();
            }
        } else {
            let mut tab = WorkspaceTab::new(entry.request.clone());
            tab.response = entry.response.clone();
            self.tabs.push(tab);
            let idx = self.tabs.len() - 1;
            self.select_tab(idx);
        }

        self.status_message = Some(format!("History ({time_label} · {status_label})"));
        true
    }
}
