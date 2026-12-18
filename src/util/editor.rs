use crate::util::config::Config;

#[derive(Debug, Clone)]
pub struct EditorState {
    /// Last successfully loaded or saved configuration.
    pub original: Config,

    /// Configuration currently being edited.
    pub draft: Config,

    /// Whether the draft differs from the original.
    pub has_changes: bool,
}

impl EditorState {
    /// Initialize editor from an existing configuration.
    pub fn new(config: Config) -> Self {
        Self {
            original: config.clone(),
            draft: config,
            has_changes: false,
        }
    }

    /// Check whether the draft differs from the original.
    pub fn update(&mut self) {
        self.has_changes = self.draft != self.original;
    }

    /// Discard changes and restore the original configuration.
    pub fn discard(&mut self) {
        self.draft = self.original.clone();
        self.has_changes = false;
    }

    /// Replace the draft with the default configuration.
    pub fn reset(&mut self) {
        self.draft = Config::default();
        self.update();
    }

    /// Mark the current draft as successfully saved.
    pub fn mark_saved(&mut self) {
        self.original = self.draft.clone();
        self.has_changes = false;
    }
}
