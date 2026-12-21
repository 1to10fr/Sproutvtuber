//! Character profile data as saved to disk.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::animation::{Blink, Flair, Motion, Shout};
use super::expression::Expression;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomExpression {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Character {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Expression key -> image path relative to the app data folder.
    pub expressions: BTreeMap<String, String>,
    pub custom_expressions: Vec<CustomExpression>,
    pub motion: Motion,
    pub blink: Blink,
    pub shout: Shout,
    pub flair: Flair,
}

impl Default for Character {
    fn default() -> Self {
        Self::new("My Sprout")
    }
}

impl Character {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: new_id(),
            name: name.into(),
            description: String::new(),
            expressions: BTreeMap::new(),
            custom_expressions: Vec::new(),
            motion: Motion::default(),
            blink: Blink::default(),
            shout: Shout::default(),
            flair: Flair::default(),
        }
    }

    pub fn image_path(&self, key: &str) -> Option<&str> {
        self.expressions.get(key).map(String::as_str)
    }

    pub fn set_image(&mut self, key: &str, rel_path: String) {
        self.expressions.insert(key.to_owned(), rel_path);
    }

    /// Unassign an image. The file on disk is never touched.
    /// Built-ins first, then this character's custom expressions.
    pub fn all_expressions(&self) -> Vec<Expression> {
        let mut v = Vec::from(Expression::built_in());
        v.extend(self.custom_expressions.iter().map(|c| Expression::Custom(c.id.clone())));
        v
    }

    pub fn has_expression(&self, e: &Expression) -> bool {
        match e {
            Expression::Custom(id) => self.custom_expressions.iter().any(|c| &c.id == id),
            _ => true,
        }
    }

    pub fn label(&self, e: &Expression) -> String {
        match e {
            Expression::Custom(id) => self
                .custom_expressions
                .iter()
                .find(|c| &c.id == id)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Custom".into()),
            other => other.default_label().to_owned(),
        }
    }

    pub fn add_custom(&mut self, name: &str) -> Expression {
        let id = format!("{}{}", new_id(), self.custom_expressions.len());
        self.custom_expressions.push(CustomExpression { id: id.clone(), name: name.to_owned() });
        Expression::Custom(id)
    }

    /// Remove the expression definition and unassign its image. The file stays on disk.
    pub fn remove_custom(&mut self, id: &str) {
        self.custom_expressions.retain(|c| c.id != id);
        self.expressions.remove(&format!("custom-{id}"));
    }

    pub fn clear_image(&mut self, key: &str) {
        self.expressions.remove(key);
    }
}

pub fn new_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    // The counter keeps ids unique even when two are made in the same millisecond.
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("c{ms:x}{:x}", COUNTER.fetch_add(1, Ordering::Relaxed))
}
