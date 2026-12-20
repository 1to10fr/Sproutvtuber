//! Character profile data as saved to disk.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Character {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Expression key -> image path relative to the app data folder.
    pub expressions: BTreeMap<String, String>,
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
        }
    }

    pub fn image_path(&self, key: &str) -> Option<&str> {
        self.expressions.get(key).map(String::as_str)
    }

    pub fn set_image(&mut self, key: &str, rel_path: String) {
        self.expressions.insert(key.to_owned(), rel_path);
    }

    /// Unassign an image. The file on disk is never touched.
    pub fn clear_image(&mut self, key: &str) {
        self.expressions.remove(key);
    }
}

pub fn new_id() -> String {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("c{ms:x}")
}
