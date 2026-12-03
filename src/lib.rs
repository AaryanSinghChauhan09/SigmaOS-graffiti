// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-graffiti: graffiti component model.
//!
//! Real implementation: graffiti_items, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraffitiItem {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraffitiError {
    EmptyGraffitiItemName,
    DuplicateGraffitiItem(String),
    EmptyEventSubject,
}

impl fmt::Display for GraffitiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyGraffitiItemName => write!(f, "graffiti_item name must not be empty"),
            Self::DuplicateGraffitiItem(id) => write!(f, "duplicate graffiti_item {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for GraffitiError {}

pub struct Graffiti {
    pub name: String,
    graffiti_items: BTreeMap<String, GraffitiItem>,
    events: BTreeMap<String, Event>,
}

impl Graffiti {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            graffiti_items: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_graffiti_item(&mut self, item: GraffitiItem) -> Result<(), GraffitiError> {
        if item.name.trim().is_empty() {
            return Err(GraffitiError::EmptyGraffitiItemName);
        }
        let id = item.id.clone();
        if self.graffiti_items.contains_key(&id) {
            return Err(GraffitiError::DuplicateGraffitiItem(id.clone()));
        }
        self.graffiti_items.insert(id, item);
        Ok(())
    }

    pub fn graffiti_item_count(&self) -> usize {
        self.graffiti_items.len()
    }

    pub fn get_graffiti_item(&self, id: &str) -> Option<&GraffitiItem> {
        self.graffiti_items.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), GraffitiError> {
        if event.subject.trim().is_empty() {
            return Err(GraffitiError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_graffiti_item(id: &str, name: &str) -> GraffitiItem {
        GraffitiItem {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = Graffiti::new("Graffiti");
        assert_eq!(m.name, "Graffiti");
        assert_eq!(m.graffiti_item_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_graffiti_item() {
        let mut m = Graffiti::new("Graffiti");
        m.add_graffiti_item(sample_graffiti_item("a1", "Alpha")).unwrap();
        assert_eq!(m.graffiti_item_count(), 1);
        assert!(m.get_graffiti_item("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = Graffiti::new("Graffiti");
        assert!(m.add_graffiti_item(sample_graffiti_item("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = Graffiti::new("Graffiti");
        m.add_graffiti_item(sample_graffiti_item("x", "One")).unwrap();
        assert!(m.add_graffiti_item(sample_graffiti_item("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = Graffiti::new("Graffiti");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
