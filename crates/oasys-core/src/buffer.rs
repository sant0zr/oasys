use ropey::Rope;

use crate::Cursor;

#[derive(Debug, Clone)]
pub struct EditorBuffer {
    rope: Rope,
    cursor: Cursor,
}

impl EditorBuffer {
    pub fn new(content: &str) -> Self {
        Self {
            rope: Rope::from_str(content),
            cursor: Cursor::new(),
        }
    }

    pub fn as_string(&self) -> String {
        self.rope.to_string()
    }

    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    fn line_content_len(&self, index: usize) -> usize {
        let line = self.rope.line(index);
        let mut len = line.len_chars();

        if len > 0 && line.char(len - 1) == '\n' {
            len -= 1;

            if len > 0 && line.char(len - 1) == '\r' {
                len -= 1;
            }
        }

        len
    }

    fn cursor_position(&self) -> usize {
        self.rope.line_to_char(self.cursor.line) + self.cursor.column
    }

    pub fn insert_char(&mut self, ch: char) {
        let position = self.cursor_position();

        self.rope.insert_char(position, ch);

        if ch == '\n' {
            self.cursor.line += 1;
            self.cursor.column = 0;
        } else {
            self.cursor.column += 1;
        }

        self.cursor.reset_preferred_column();
    }

    pub fn insert_str(&mut self, content: &str) {
        for ch in content.chars() {
            self.insert_char(ch);
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor.column > 0 {
            let position = self.cursor_position();

            self.rope.remove(position - 1..position);
            self.cursor.column -= 1;
        } else if self.cursor.line > 0 {
            let previous_line = self.cursor.line - 1;
            let previous_len = self.line_content_len(previous_line);

            let current_start = self.rope.line_to_char(self.cursor.line);

            let previous_end = self.rope.line_to_char(previous_line) + previous_len;

            self.rope.remove(previous_end..current_start);

            self.cursor.line -= 1;
            self.cursor.column = previous_len;
        }

        self.cursor.reset_preferred_column();
    }

    pub fn delete(&mut self) {
        let line = self.cursor.line;
        let column = self.cursor.column;
        let line_len = self.line_content_len(line);

        if column < line_len {
            let position = self.cursor_position();
            self.rope.remove(position..position + 1);
        } else if line + 1 < self.line_count() {
            let start = self.rope.line_to_char(line);
            let next_start = self.rope.line_to_char(line + 1);

            self.rope.remove(start + line_len..next_start);
        }

        self.cursor.reset_preferred_column();
    }

    pub fn move_left(&mut self) {
        if self.cursor.column > 0 {
            self.cursor.column -= 1;
        } else if self.cursor.line > 0 {
            self.cursor.line -= 1;
            self.cursor.column = self.line_content_len(self.cursor.line);
        }

        self.cursor.reset_preferred_column();
    }

    pub fn move_right(&mut self) {
        let line_len = self.line_content_len(self.cursor.line);

        if self.cursor.column < line_len {
            self.cursor.column += 1;
        } else if self.cursor.line + 1 < self.line_count() {
            self.cursor.line += 1;
            self.cursor.column = 0;
        }

        self.cursor.reset_preferred_column();
    }

    pub fn move_up(&mut self) {
        if self.cursor.line == 0 {
            return;
        }

        let target = self.cursor.preferred_column.unwrap_or(self.cursor.column);

        self.cursor.line -= 1;
        self.cursor.column = target.min(self.line_content_len(self.cursor.line));

        self.cursor.preferred_column = Some(target);
    }

    pub fn move_down(&mut self) {
        if self.cursor.line + 1 >= self.line_count() {
            return;
        }

        let target = self.cursor.preferred_column.unwrap_or(self.cursor.column);

        self.cursor.line += 1;
        self.cursor.column = target.min(self.line_content_len(self.cursor.line));

        self.cursor.preferred_column = Some(target);
    }

    pub fn move_to(&mut self, line: usize, column: usize) {
        if line >= self.line_count() {
            return;
        }

        self.cursor.line = line;
        self.cursor.column = column.min(self.line_content_len(line));

        self.cursor.reset_preferred_column();
    }
}

impl Default for EditorBuffer {
    fn default() -> Self {
        Self::new("")
    }
}
