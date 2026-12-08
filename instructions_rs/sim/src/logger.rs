use core::fmt::{self, Display};

#[derive(PartialEq, Eq)]
pub enum EntryCategory {
    HardwareUpdate,
    Debug,
    Fatal,
}

impl Display for EntryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryCategory::HardwareUpdate => write!(f, "HWD"),
            EntryCategory::Debug => write!(f, "DBG"),
            EntryCategory::Fatal => write!(f, "FTL"),
        }
    }
}

pub struct LoggerEntry {
    category: EntryCategory,
    message: String,
}

impl LoggerEntry {
    pub fn new(category: EntryCategory, message: String) -> Self {
        Self { category, message }
    }
}

pub struct Logger {
    entries: Vec<LoggerEntry>,
    kept_categories: Vec<EntryCategory>,
}

impl Logger {
    pub fn new(kept_categories: Vec<EntryCategory>) -> Self {
        Self {
            entries: Vec::new(),
            kept_categories,
        }
    }

    pub fn add_entry(&mut self, entry: LoggerEntry) {
        if self
            .kept_categories
            .iter()
            .find(|e| **e == entry.category)
            .is_some()
        {
            println!("{}: {}", entry.category, entry.message.as_str());
            self.entries.push(entry);
        }
    }
}
