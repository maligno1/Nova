//! State and behavior for the first NOVA desktop shell milestone.
//!
//! This module deliberately contains UI-independent state. The compositor or
//! a future Wayland shell client can render it without duplicating policy.

/// An application entry shown by the NOVA launcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Application {
    /// Stable desktop application identifier.
    pub id: String,
    /// Human-readable application name.
    pub name: String,
    /// Optional descriptive text used by launcher search.
    pub description: String,
    /// Command used to start the application.
    pub command: String,
}

impl Application {
    /// Construct an application entry.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        command: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            command: command.into(),
        }
    }

    fn matches(&self, query: &str) -> bool {
        let query = normalize_search_text(query);
        query.is_empty()
            || normalize_search_text(&self.name).contains(&query)
            || normalize_search_text(&self.description).contains(&query)
            || normalize_search_text(&self.id).contains(&query)
    }
}

/// Normalize text for accent-insensitive launcher matching.
fn normalize_search_text(value: &str) -> String {
    value
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// State shared by the panel, launcher, and workspace switcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopState {
    applications: Vec<Application>,
    workspace_count: usize,
    active_workspace: usize,
    launcher_open: bool,
    launcher_query: String,
}

impl Default for DesktopState {
    fn default() -> Self {
        Self::new(4, Vec::new())
    }
}

impl DesktopState {
    /// Create a desktop state with at least one workspace.
    #[must_use]
    pub fn new(workspace_count: usize, applications: Vec<Application>) -> Self {
        Self {
            applications,
            workspace_count: workspace_count.max(1),
            active_workspace: 0,
            launcher_open: false,
            launcher_query: String::new(),
        }
    }

    /// Number of configured workspaces.
    #[must_use]
    pub const fn workspace_count(&self) -> usize {
        self.workspace_count
    }

    /// Currently selected workspace, zero-based.
    #[must_use]
    pub const fn active_workspace(&self) -> usize {
        self.active_workspace
    }

    /// Select a workspace. Returns false when the index is out of range.
    pub fn switch_workspace(&mut self, index: usize) -> bool {
        if index >= self.workspace_count {
            return false;
        }
        self.active_workspace = index;
        true
    }

    /// Move to the next workspace, wrapping at the end.
    pub fn next_workspace(&mut self) {
        self.active_workspace = (self.active_workspace + 1) % self.workspace_count;
    }

    /// Move to the previous workspace, wrapping at the beginning.
    pub fn previous_workspace(&mut self) {
        self.active_workspace = if self.active_workspace == 0 {
            self.workspace_count - 1
        } else {
            self.active_workspace - 1
        };
    }

    /// Whether the application launcher is visible.
    #[must_use]
    pub const fn launcher_open(&self) -> bool {
        self.launcher_open
    }

    /// Open the launcher and reset its previous search.
    pub fn open_launcher(&mut self) {
        self.launcher_open = true;
        self.launcher_query.clear();
    }

    /// Close the launcher.
    pub fn close_launcher(&mut self) {
        self.launcher_open = false;
        self.launcher_query.clear();
    }

    /// Update the launcher's search query.
    pub fn set_launcher_query(&mut self, query: impl Into<String>) {
        self.launcher_query = query.into();
    }

    /// Current launcher query.
    #[must_use]
    pub fn launcher_query(&self) -> &str {
        &self.launcher_query
    }

    /// Applications matching the current launcher query.
    #[must_use]
    pub fn launcher_results(&self) -> Vec<&Application> {
        self.applications
            .iter()
            .filter(|application| application.matches(&self.launcher_query))
            .collect()
    }

    /// Add or replace an application by its stable identifier.
    pub fn register_application(&mut self, application: Application) {
        if let Some(existing) = self
            .applications
            .iter_mut()
            .find(|existing| existing.id == application.id)
        {
            *existing = application;
        } else {
            self.applications.push(application);
        }
    }

    /// Find an application by its stable identifier.
    #[must_use]
    pub fn application(&self, id: &str) -> Option<&Application> {
        self.applications
            .iter()
            .find(|application| application.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::{Application, DesktopState};

    fn desktop() -> DesktopState {
        DesktopState::new(
            4,
            vec![
                Application::new(
                    "org.nova.files",
                    "Archivos",
                    "Explorador de archivos",
                    "nova-files",
                ),
                Application::new(
                    "org.nova.terminal",
                    "Terminal",
                    "Consola del sistema",
                    "nova-terminal",
                ),
                Application::new(
                    "org.nova.settings",
                    "Ajustes",
                    "Configuración del sistema",
                    "nova-settings",
                ),
            ],
        )
    }

    #[test]
    fn workspace_switching_validates_and_wraps() {
        let mut state = desktop();
        assert!(state.switch_workspace(2));
        assert_eq!(state.active_workspace(), 2);
        assert!(!state.switch_workspace(4));
        state.next_workspace();
        assert_eq!(state.active_workspace(), 3);
        state.next_workspace();
        assert_eq!(state.active_workspace(), 0);
        state.previous_workspace();
        assert_eq!(state.active_workspace(), 3);
    }

    #[test]
    fn launcher_filters_name_description_and_identifier() {
        let mut state = desktop();
        state.open_launcher();
        assert!(state.launcher_open());
        assert_eq!(state.launcher_results().len(), 3);
        state.set_launcher_query("terminal");
        assert_eq!(state.launcher_results()[0].id, "org.nova.terminal");
        state.set_launcher_query("org.nova.files");
        assert_eq!(state.launcher_results()[0].name, "Archivos");
        state.set_launcher_query("no existe");
        assert_eq!(state.launcher_results().len(), 0);
    }

    #[test]
    fn launcher_search_ignores_spanish_accents_and_case() {
        let mut state = desktop();
        state.open_launcher();
        state.set_launcher_query("CONFIGURACION");
        assert_eq!(state.launcher_results().len(), 1);
        assert_eq!(state.launcher_results()[0].id, "org.nova.settings");
        state.set_launcher_query("consola");
        assert_eq!(state.launcher_results().len(), 1);
        assert_eq!(state.launcher_results()[0].id, "org.nova.terminal");
    }

    #[test]
    fn launcher_close_clears_query() {
        let mut state = desktop();
        state.open_launcher();
        state.set_launcher_query("archivos");
        state.close_launcher();
        assert!(!state.launcher_open());
        assert_eq!(state.launcher_query(), "");
    }

    #[test]
    fn application_registration_replaces_matching_identifier() {
        let mut state = desktop();
        state.register_application(Application::new(
            "org.nova.files",
            "NOVA Files",
            "Gestor de archivos",
            "nova-files",
        ));
        assert_eq!(state.launcher_results().len(), 3);
        assert_eq!(
            state.application("org.nova.files").unwrap().name,
            "NOVA Files"
        );
    }

    #[test]
    fn zero_workspaces_is_normalized_to_one() {
        let mut state = DesktopState::new(0, Vec::new());
        assert_eq!(state.workspace_count(), 1);
        assert!(state.switch_workspace(0));
        assert!(!state.switch_workspace(1));
    }
}
