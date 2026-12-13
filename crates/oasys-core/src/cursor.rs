#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    pub line: usize,
    pub column: usize,
    pub(crate) preferred_column: Option<usize>,
}

impl Cursor {
    pub fn new() -> Self {
        Self {
            line: 0,
            column: 0,
            preferred_column: None,
        }
    }

    pub(crate) fn reset_preferred_column(&mut self) {
        self.preferred_column = None;
    }
}

impl Default for Cursor {
    fn default() -> Self {
        Self::new()
    }
}
