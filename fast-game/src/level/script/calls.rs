//! Reads the scripts of the recent editor, which look like a program: `timer(t=1) { ctrigger(id=12); }`.

use crate::geometry::{CELL_SIZE, Cell, Position};
use crate::level::LevelError;

/// `name(key=value, key=value) { what is inside }`
#[derive(Debug)]
pub struct Call<'text> {
    pub name: &'text str,
    arguments: &'text str,
    pub inside: Vec<Call<'text>>,
}

/// Skips what is not a call, such as `NO_NEXT_LEVEL = 1;`.
pub fn read_all(text: &str) -> Vec<Call<'_>> {
    let mut rest = text;
    let mut calls = Vec::new();
    while let Some((before, after)) = rest.split_once('(') {
        let Some((arguments, after)) = after.split_once(')') else { break };
        let (inside, after) = split_what_is_inside(after);
        let is_part_of_a_name = |character: char| character.is_alphanumeric() || character == '_';
        let name = before.trim_end().rsplit(|character| !is_part_of_a_name(character)).next().unwrap_or("");
        calls.push(Call { name, arguments, inside: read_all(inside) });
        rest = after;
    }
    calls
}

pub fn contain(calls: &[Call], name: &str) -> bool {
    calls.iter().any(|call| call.name == name || contain(&call.inside, name))
}

/// A call without braces ends with a semicolon.
fn split_what_is_inside(after: &str) -> (&str, &str) {
    let Some(start) = after.find(['{', ';', '(']).filter(|&start| after[start..].starts_with('{')) else {
        return ("", after);
    };
    let mut depth = 0;
    for (place, character) in after[start..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return (&after[start + 1..start + place], &after[start + place + 1..]);
        }
    }
    (&after[start + 1..], "")
}

impl Call<'_> {
    pub fn text(&self, name: &'static str) -> Result<&str, LevelError> {
        let pairs = self.arguments.split(',').filter_map(|argument| argument.split_once('='));
        let mut values = pairs.filter(|(key, _)| key.trim() == name).map(|(_, value)| value.trim());
        values.next().map(|value| value.trim_matches('"')).ok_or(LevelError::MissingSection(name))
    }

    pub fn number(&self, name: &'static str) -> Result<f64, LevelError> {
        self.text(name)?.parse().map_err(|_| LevelError::MissingSection(name))
    }

    /// It may be between two columns.
    pub fn standing_position(&self) -> Result<Position, LevelError> {
        let columns_from_the_cell = self.number("x")?.fract();
        Ok(self.cell()?.standing_position().shifted(columns_from_the_cell * CELL_SIZE))
    }

    pub fn cell(&self) -> Result<Cell, LevelError> {
        self.cell_at("x", "y")
    }

    pub fn cell_at(&self, column: &'static str, row: &'static str) -> Result<Cell, LevelError> {
        Ok(Cell { column: self.number(column)? as i32, row: self.number(row)? as i32 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trigger_contains_its_effects() {
        let calls = read_all("attach() { NO_NEXT_LEVEL = 1; music(id=4); } timer(t=1) { ctrigger(id=12); }");

        let names: Vec<(&str, &str)> = calls.iter().map(|call| (call.name, call.inside[0].name)).collect();
        assert_eq!(names, [("attach", "music"), ("timer", "ctrigger")]);
        assert_eq!(calls[1].number("t"), Ok(1.0));
    }

    #[test]
    fn a_trigger_may_forget_itself_after_its_effects() {
        let calls = read_all("pos(x=12, y=11, d=1) detach { spec(x=9, y=7, i=39); } end() {}");

        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].inside[0].cell(), Ok(Cell { column: 9, row: 7 }));
    }

    #[test]
    fn triggers_contain_other_ones() {
        let calls =
            read_all("timer(t=2) { kill(sid=1); timer(t=3, rel=1) detach { music(id=\"x\"); } } end() {}");

        assert_eq!(calls[0].inside[1].inside[0].text("id"), Ok("x"));
        assert_eq!(calls[1].name, "end");
    }
}
