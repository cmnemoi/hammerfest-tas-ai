use crate::geometry::Cell;
use crate::level::LevelError;

/// A tag of a script, with what is inside.
#[derive(Debug)]
pub struct Element<'text> {
    pub name: &'text str,
    attributes: &'text str,
    pub children: Vec<Element<'text>>,
}

pub fn read_all(text: &str) -> Vec<Element<'_>> {
    let mut rest = text;
    read_siblings(&mut rest)
}

/// Reads up to the end of the tag that contains them.
fn read_siblings<'text>(rest: &mut &'text str) -> Vec<Element<'text>> {
    let mut siblings = Vec::new();
    while let Some((_, after)) = rest.split_once('<') {
        let Some((tag, after)) = after.split_once('>') else { break };
        *rest = after;
        if tag.starts_with('/') {
            break;
        }
        let (name, attributes) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let children = if tag.ends_with('/') { Vec::new() } else { read_siblings(rest) };
        siblings.push(Element { name: name.trim_end_matches('/'), attributes, children });
    }
    siblings
}

impl Element<'_> {
    pub fn has(&self, name: &'static str) -> bool {
        self.attribute(name).is_some()
    }

    pub fn cell(&self, column: &'static str, row: &'static str) -> Result<Cell, LevelError> {
        Ok(Cell { column: self.number(column)? as i32, row: self.number(row)? as i32 })
    }

    pub fn number(&self, name: &'static str) -> Result<f64, LevelError> {
        let value = self.attribute(name).and_then(|value| value.parse().ok());
        value.ok_or(LevelError::MissingSection(name))
    }

    fn attribute(&self, name: &'static str) -> Option<&str> {
        let mut words = self.attributes.split('"');
        while let (Some(key), Some(value)) = (words.next(), words.next()) {
            if key.trim().trim_end_matches('=') == name {
                return Some(value);
            }
        }
        None
    }
}
